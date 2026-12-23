//! Owned and updated on the GPUI thread. Quit bypasses the foreground event queue.

use std::sync::{Arc, Mutex};

use ssr_guard::language;
use ssr_types::app::{Language, Snapshot};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::{Event, Events, post};
use crate::ending::Ending;
use crate::log;
use crate::tray::{self, Toggle};

pub(super) struct Tray {
    icon: TrayIcon,
    open: MenuItem,
    toggle: MenuItem,
    quit: MenuItem,
    action: Arc<Mutex<Toggle>>,
    language: Language,
}

impl Tray {
    pub fn new(language: Language) -> gpui_kit::Result<Self> {
        let open = MenuItem::with_id("open", tray::open(language), true, None);
        let toggle = MenuItem::with_id("toggle", Toggle::Unavailable.text(language), false, None);
        let quit = MenuItem::with_id("quit", tray::quit(language), true, None);
        let menu = Menu::with_items(&[&open, &toggle, &PredefinedMenuItem::separator(), &quit])?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_icon(Icon::from_resource(1, None)?)
            .with_tooltip(language::title(language))
            .build()?;
        Ok(Self {
            icon,
            open,
            toggle,
            quit,
            action: Arc::new(Mutex::new(Toggle::Unavailable)),
            language,
        })
    }

    pub fn listen(&self, tx: Events, ending: Ending) {
        let clicks = tx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                post(&clicks, Event::Open);
            }
        }));
        let action = self.action.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| match event.id().as_ref() {
            "open" => post(&tx, Event::Open),
            "toggle" => {
                if let Ok(toggle) = action.lock()
                    && *toggle != Toggle::Unavailable
                {
                    post(&tx, Event::Toggle(*toggle));
                }
            }
            "quit" => ending.request(0),
            _ => {}
        }));
    }

    pub fn toggle(&self) -> Toggle {
        self.action
            .lock()
            .map_or(Toggle::Unavailable, |action| *action)
    }

    pub fn show(&mut self, snapshot: &Snapshot) {
        let language = snapshot.language;
        let toggle = Toggle::of(&snapshot.phase);
        if self.language == language && self.toggle() == toggle {
            return;
        }
        self.language = language;
        self.open.set_text(tray::open(language));
        self.toggle.set_text(toggle.text(language));
        if let Ok(mut action) = self.action.lock() {
            *action = toggle;
        }
        self.toggle.set_enabled(toggle.intent().is_some());
        self.quit.set_text(tray::quit(language));
        if let Err(error) = self.icon.set_tooltip(Some(language::title(language))) {
            log::line(&format!(
                "shell: the tray tooltip could not change: {error}"
            ));
        }
    }
}
