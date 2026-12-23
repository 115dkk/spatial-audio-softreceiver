//! Both the headless and the interactive window follow the same script.

use anyhow::{Context, Result, ensure};
use gpui_kit::test::{ElementSnapshot, TestWindowExt};
use gpui_kit::{App, ElementId, Window};
use screen_kit::stage::Stage;
use ssr_types::app::{Language, NextAction, UserError};

use crate::scenes::Step;

pub fn recording_error(language: Language) -> UserError {
    UserError {
        message: ssr_i18n::supervisor::diagnostic_recording_unavailable(language).into(),
        next: NextAction::None,
    }
}

pub trait Controls {
    fn find(&mut self, handle: &str) -> Option<ElementSnapshot>;
    fn focus(&mut self, handle: &str) -> Result<()>;
    fn click(&mut self, handle: &str);

    fn visible(&mut self, handle: &str) -> bool {
        self.find(handle).is_some_and(|it| it.visible())
    }

    fn press_button(&mut self, handle: &str) -> Result<()> {
        ensure!(self.visible(handle), "{handle} not in sight");
        self.click(handle);
        Ok(())
    }

    fn step(&mut self, step: Step) -> Result<()> {
        match step {
            Step::Click(handle) => self.press_button(handle)?,
            Step::Focus(handle) => {
                self.find(handle)
                    .with_context(|| format!("missing {handle}"))?;
                self.focus(handle)?;
            }
            Step::Choose(select, value) => {
                let option = format!("{select}-{value}");
                if !self.visible(&option) {
                    self.press_button(select)?;
                }
                self.press_button(&option)?;
            }
            Step::Shows(handle) => ensure!(self.visible(handle), "{handle} not in sight"),
        }
        Ok(())
    }
}

impl Controls for Stage {
    fn find(&mut self, handle: &str) -> Option<ElementSnapshot> {
        Stage::find(self, handle)
    }
    fn click(&mut self, handle: &str) {
        Stage::click(self, handle);
    }
    fn focus(&mut self, handle: &str) -> Result<()> {
        Stage::focus(self, handle);
        Ok(())
    }
}

fn id(handle: &str) -> ElementId {
    ElementId::Name(handle.to_owned().into())
}

impl Controls for (&mut Window, &mut App) {
    fn find(&mut self, handle: &str) -> Option<ElementSnapshot> {
        self.0.try_find(id(handle))
    }
    fn click(&mut self, handle: &str) {
        self.0.click(id(handle), self.1);
    }
    fn focus(&mut self, handle: &str) -> Result<()> {
        for _ in 0..400 {
            if self
                .find(handle)
                .is_some_and(|it| it.try_focused() == Ok(Some(true)))
            {
                return Ok(());
            }
            self.0.press("tab", self.1);
        }
        anyhow::bail!("Tab does not reach {handle}")
    }
}
