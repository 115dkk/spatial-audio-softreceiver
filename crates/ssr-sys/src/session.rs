#![allow(unsafe_code)]

//! Session broadcasts must not depend on the UI thread or its app borrow (ADR 0048).

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{OnceLock, mpsc};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MSG,
    PostQuitMessage, RegisterClassW, SendMessageW, WM_APP, WM_CLOSE, WM_ENDSESSION,
    WM_QUERYENDSESSION, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{Error, PCWSTR, w};

const CLASS: PCWSTR = w!("SpatialSoftReceiver.SessionWatch");

thread_local! {
    // Each watch owns a thread, so no pointer needs to cross the window procedure.
    static END: Cell<Option<Box<dyn FnOnce()>>> = const { Cell::new(None) };
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("session thread: {0}")]
    Thread(#[from] std::io::Error),
    #[error("session window: {0}")]
    Window(#[from] Error),
    #[error("session thread stopped before creating its window")]
    Stopped,
}

/// Calls `end` when Windows ends the session, and keeps the session from ending until it returns.
#[derive(Debug)]
pub struct SessionWatch {
    window: HWND,
    thread: Option<JoinHandle<()>>,
}

impl SessionWatch {
    pub fn start(end: impl FnOnce() + Send + 'static) -> Result<Self, SessionError> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("ssr-session".into())
            .spawn(move || {
                END.set(Some(Box::new(end)));
                let window = match create_window() {
                    Ok(window) => window,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return;
                    }
                };
                // Only the opaque handle value crosses threads, never window storage.
                if ready.send(Ok(window.0 as usize)).is_ok() {
                    let mut message = MSG::default();
                    // SAFETY: message is writable, with no window or message filter.
                    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
                        // SAFETY: GetMessageW just supplied this thread's message.
                        unsafe { DispatchMessageW(&message) };
                    }
                }
                // SAFETY: the creating thread owns this window until the loop ends.
                let _ = unsafe { DestroyWindow(window) };
            })?;
        let handle = started.recv().map_err(|_| SessionError::Stopped)??;
        Ok(Self {
            window: HWND(handle as *mut _),
            thread: Some(thread),
        })
    }

    fn send(&self, message: u32, value: usize) -> LRESULT {
        // SAFETY: the watch owns this window; these messages carry no pointers.
        unsafe { SendMessageW(self.window, message, Some(WPARAM(value)), None) }
    }
}

impl Drop for SessionWatch {
    fn drop(&mut self) {
        self.send(WM_APP, 0);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn create_window() -> windows::core::Result<HWND> {
    // SAFETY: null selects the executable, which outlives the window class.
    let instance = unsafe { GetModuleHandleW(None) }?.into();
    static REGISTERED: OnceLock<windows::core::Result<()>> = OnceLock::new();
    REGISTERED
        .get_or_init(|| {
            let class = WNDCLASSW {
                hInstance: instance,
                lpszClassName: CLASS,
                lpfnWndProc: Some(window_proc),
                ..Default::default()
            };
            // SAFETY: the procedure and NUL-terminated class name have static lifetime.
            if unsafe { RegisterClassW(&class) } == 0 {
                return Err(Error::from_thread());
            }
            Ok(())
        })
        .clone()?;
    // SAFETY: registered above, no borrowed data. A hidden top-level window
    // receives broadcasts, unlike a message-only window.
    unsafe {
        CreateWindowExW(
            Default::default(),
            CLASS,
            w!(""),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_QUERYENDSESSION => return LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                // Take before calling: even a nested broadcast cannot run it twice.
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if let Some(end) = END.take() {
                        end();
                    }
                }));
            }
        }
        WM_CLOSE => {} // Only the owner tears down the watch.
        WM_APP => {
            // SAFETY: quit only the current watch thread's message loop.
            unsafe { PostQuitMessage(0) };
        }
        // SAFETY: pass the original window procedure arguments through unchanged.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn end_session_waits_for_the_callback_but_a_cancel_does_not_consume_it() {
        let (entered, started) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let (finished, done) = mpsc::channel();
        let watch = SessionWatch::start(move || {
            entered.send(()).unwrap();
            resume.recv_timeout(Duration::from_secs(5)).unwrap();
            finished.send(()).unwrap();
        })
        .unwrap();
        assert_eq!(watch.send(WM_QUERYENDSESSION, 0), LRESULT(1));
        assert_eq!(watch.send(WM_ENDSESSION, 0), LRESULT(0));
        assert!(started.try_recv().is_err());
        let helper = thread::spawn(move || {
            started.recv_timeout(Duration::from_secs(5)).unwrap();
            release.send(()).unwrap();
        });
        assert_eq!(watch.send(WM_ENDSESSION, 1), LRESULT(0));
        done.try_recv().unwrap();
        helper.join().unwrap();
    }
}
