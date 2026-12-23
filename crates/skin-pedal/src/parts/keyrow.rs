//! A row of illuminated keys with printed names, one of which is lit.

use gpui_kit::base::{Button, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, IntoElement, Role, SharedString, Window, div, relative};

use super::choice::{Rove, Stop};
use super::key::{Cap as _, IKey};
use crate::scope::Scope;

/// Illuminated keys with printed names, one of which is lit: for choices
/// whose number is not fixed (outputs, apps) and for more than three.
#[derive(IntoElement)]
pub(crate) struct KeyRow {
    scope: Scope,
    /// The row's own handle.
    region: SharedString,
    label: SharedString,
    about: Option<SharedString>,
    stops: Vec<(Stop, Option<SharedString>)>,
    /// How many keys stand in each line; all in one, wrapping, when empty.
    lines: Vec<usize>,
    /// Every key as wide as this, so lines under each other keep columns.
    column: Option<f32>,
    /// Three even columns across the whole row.
    thirds: bool,
    /// The names beside the keys: for names as long as a device's. In as
    /// many columns as this much room holds.
    beside: Option<f32>,
    small: bool,
    locked: bool,
    /// The key whose intent is in flight.
    sending: Option<usize>,
}

impl KeyRow {
    pub(crate) fn new(
        scope: &Scope,
        region: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            scope: scope.clone(),
            region: region.into(),
            label: label.into(),
            about: None,
            stops: Vec::new(),
            lines: Vec::new(),
            column: None,
            thirds: false,
            beside: None,
            small: false,
            locked: false,
            sending: None,
        }
    }

    pub(crate) fn stop(mut self, stop: Stop, detail: Option<SharedString>) -> Self {
        self.stops.push((stop, detail));
        self
    }

    pub(crate) fn about(mut self, about: Option<SharedString>) -> Self {
        self.about = about;
        self
    }

    pub(crate) fn lines(mut self, lines: Vec<usize>, column: f32) -> Self {
        self.lines = lines;
        self.column = Some(column);
        self
    }

    pub(crate) fn thirds(mut self) -> Self {
        self.thirds = true;
        self
    }

    pub(crate) fn columns(mut self, room: f32) -> Self {
        self.beside = Some(room);
        self
    }

    pub(crate) fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub(crate) fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    pub(crate) fn sending(mut self, sending: Option<usize>) -> Self {
        self.sending = sending;
        self
    }
}

/// Between two keys of a line.
const GAP: f32 = 20.;

/// How wide each of `count` keys with its name beside it is, so that lines
/// under each other keep columns: as many as `room` holds of a device's
/// usual name, none wider than a long one. A room too narrow for one, or
/// not known, takes a key a line.
fn beside(room: f32, count: usize) -> f32 {
    let fit = ((room + GAP) / (240. + GAP)).floor();
    let across = fit.min(count as f32).max(1.);
    let width = ((room - GAP * (across - 1.)) / across).floor();
    if width < 100. { 300. } else { width.min(340.) }
}

impl RenderOnce for KeyRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let rove = Rove::new(
            self.stops.iter().map(|(stop, _)| stop),
            self.locked,
            window,
            cx,
        );
        let count = self.stops.len();
        let mut keys = Vec::with_capacity(count);
        for (index, (stop, detail)) in self.stops.iter().enumerate() {
            let mut key = IKey::new(scope, stop.key.clone(), stop.label.clone())
                .lit(stop.chosen)
                .detail(detail.clone())
                .off(stop.off)
                .locked(self.locked)
                .busy(self.sending == Some(index));
            if self.small {
                key = key.small();
            }
            if self.beside.is_some() {
                key = key.beside();
            }
            let part = key.part();
            let button =
                key.common
                    .build(part, stop.chosen, Some((&rove, index, stop)), window, cx);
            keys.push(match (self.column, self.beside) {
                (Some(column), _) => button.w(scope.px(column)),
                (None, Some(room)) => button.w(scope.px(beside(room, count))),
                (None, None) if self.thirds => button.w(relative(1. / 3.)).flex_none(),
                (None, None) => button.max_w(scope.px(190.)),
            });
        }
        let gap = if self.column.is_some() || self.thirds {
            0.
        } else {
            GAP
        };
        let line = |keys: Vec<Button>| {
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap_x(scope.px(gap))
                .gap_y(scope.px(12.))
                .children(keys)
        };
        let row = div()
            .id(ElementId::Name(self.region.clone()))
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(self.label.clone())
            .on_key_down(rove.keys())
            .flex()
            .flex_col()
            .gap(scope.px(10.));
        let row = match &self.about {
            Some(about) => row.aria_description(about.clone()),
            None => row,
        };
        if self.lines.is_empty() {
            return row.child(line(keys));
        }
        let mut keys = keys.into_iter();
        let mut left = count;
        let mut sizes = self.lines.iter().copied();
        let mut lines = Vec::new();
        while left > 0 {
            let size = sizes.next().unwrap_or(left).clamp(1, left);
            lines.push(line(keys.by_ref().take(size).collect()));
            left -= size;
        }
        row.children(lines)
    }
}
