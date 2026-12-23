//! Control-thread notifications and guard heartbeats. No UI handles cross threads.

use std::io::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ssr_types::EngineStatus;
use ssr_types::app::{Heartbeat, Phase, Snapshot};

use super::{Event, Events, post};
use crate::{control, desktop::Delivery, log};

pub(super) struct Emitter {
    pub tx: Events,
    pub heartbeat_enabled: bool,
    pub heartbeat_broken: AtomicBool,
    // A caught panic also calls quit(), but without publishing Phase::Quit.
    pub clean: Arc<AtomicBool>,
}

impl control::Emitter for Emitter {
    fn snapshot(&self, snapshot: &Snapshot) {
        if snapshot.phase == Phase::Quit {
            self.clean.store(true, Ordering::Release);
        }
        post(&self.tx, Event::Snapshot(Box::new(snapshot.clone())));
    }

    fn meters(&self, status: &EngineStatus) {
        // Snapshots stay lossless even when the foreground pump stalls.
        if self.tx.len() <= 64 {
            let _ = self.tx.try_send(Delivery::Meter(Box::new(status.clone())));
        }
    }

    fn heartbeat(&self, heartbeat: &Heartbeat) {
        if !self.heartbeat_enabled || self.heartbeat_broken.load(Ordering::Relaxed) {
            return;
        }
        let stdout = std::io::stdout();
        let mut stdout = stdout.lock();
        let written = serde_json::to_writer(&mut stdout, heartbeat)
            .and_then(|()| writeln!(stdout).map_err(serde_json::Error::io))
            .and_then(|()| stdout.flush().map_err(serde_json::Error::io));
        if let Err(error) = written
            && !self.heartbeat_broken.swap(true, Ordering::Relaxed)
        {
            log::line(&format!("shell: the heartbeat pipe failed: {error}"));
        }
    }

    fn quit(&self) {
        log::line("shell: the supervisor quit");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Emitter as _;

    #[test]
    fn a_stalled_pump_drops_meters_only_above_the_backlog_limit() {
        let (tx, rx) = async_channel::unbounded();
        let emitter = Emitter {
            tx,
            heartbeat_enabled: false,
            heartbeat_broken: AtomicBool::new(false),
            clean: Arc::default(),
        };
        let status = EngineStatus::default();
        for _ in 0..100 {
            emitter.meters(&status);
        }
        assert_eq!(rx.len(), 65);
        post(&emitter.tx, Event::Exit);
        assert_eq!(rx.len(), 66);
        while rx.try_recv().is_ok() {}
        emitter.meters(&status);
        assert_eq!(rx.len(), 1);
    }
}
