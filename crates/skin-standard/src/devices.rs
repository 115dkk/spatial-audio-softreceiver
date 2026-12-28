//! A list of devices with a button on each but the one in use.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{FontWeight, IntoElement, Role, SharedString, div};
use screen_kit::{print, px};
use ssr_types::app::{Intent, OutputChoice};
use ssr_types::ports::DeviceId;

use crate::theme::{self, CARD, CONTROL};
use crate::ui::{Ui, sized};

/// What the list shows and sends.
#[derive(Debug)]
pub struct Devices<'a> {
    /// The handle of the whole list (ADR 0041).
    pub region: &'static str,
    pub label: &'static str,
    /// The buttons' handles are this and the device's place.
    pub key: &'static str,
    pub list: &'a [OutputChoice],
    pub current: Option<&'a OutputChoice>,
    /// Why nothing can be chosen now.
    pub locked: Option<&'static str>,
    pub intent: fn(DeviceId) -> Intent,
}

impl Ui {
    pub fn devices(&self, devices: Devices<'_>) -> impl IntoElement + use<> {
        let Devices {
            region,
            label,
            key,
            list,
            current,
            locked,
            intent,
        } = devices;
        let c = self.c;
        // In a card it is a frame inside another; on the first run's page it is
        // the card.
        let (corner, left, right) = if self.is_setup() {
            (CARD, self.pad(), 16.)
        } else {
            (CONTROL, 16., 10.)
        };
        let rows = list.iter().enumerate().map(|(at, device)| {
            let in_use = current.is_some_and(|it| it.id == device.id);
            let choose = intent(device.id.clone());
            let sending = self.sending.as_deref() == Some(&choose);
            let control = if in_use {
                self.tag(self.t.status.current_output).into_any_element()
            } else {
                self.press(format!("{key}-{at}"), self.t.wizard.use_output)
                    .small()
                    .disabled(locked.is_some())
                    .waits()
                    .spinning(sending, self.t.profile.switching)
                    .of(device.name.clone())
                    .about(locked)
                    .on_click(self.sends(choose))
                    .into_any_element()
            };
            div()
                .id(SharedString::from(format!("{key}-row-{at}")))
                .role(Role::ListItem)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .min_h(px(52.))
                .py(px(8.))
                .pl(px(left))
                .pr(px(right))
                .when(at > 0, |it| it.border_t(px(1.)).border_color(c.line))
                .child(
                    sized(theme::BODY)
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c.ink)
                        .child(print(device.name.clone())),
                )
                .child(control)
        });
        div()
            .id(region)
            .test_support()
            .role(Role::List)
            .aria_label(label)
            .flex()
            .flex_col()
            .rounded(px(corner))
            .bg(c.surface)
            .border(px(1.))
            .border_color(c.line)
            .children(rows)
    }
}
