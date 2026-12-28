//! Keys (법칙 3). An illuminated push button for what has a state to show:
//! a machined bezel, a ring of light and in it a dished metal actuator that
//! sinks when pressed. A plain momentary key for an action that leaves no
//! state: a keycap in a rectangular slot.

use gpui_kit::accesskit::Toggled;
use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FocusHandle, IntoElement, Role, SharedString, Window, div,
    linear_color_stop, linear_gradient,
};
use screen_kit::px;

use super::choice::{Press, Rove, Stop, focus_of, focus_ring, near, travels};
use super::keyart::{Mark, Ring, actuator_svg, arrow_svg, bezel_svg, cap_svg, slot_shadows};
use super::led::blink;
use super::print::{LABEL, Type, plain};
use crate::materials::{cast, drawing};
use crate::scope::Scope;
use crate::theme::Tone;

/// The name printed by a key.
const NAMED: Type = LABEL.leading(1.3);
/// A quieter line under it.
const DETAIL: Type = Type::new(11., 500).quiet().leading(1.35);

/// How a key stands with a screen reader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Means {
    #[default]
    Push,
    /// It stays in while something stands open.
    Opens(bool),
    /// It is on or off.
    Latch(bool),
    Tab(bool),
}

/// Where the name is printed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Named {
    #[default]
    Under,
    Beside,
    /// Not at all: a matrix prints its names once, at its heads.
    Not,
}

/// What both kinds of key carry.
pub(crate) struct Common {
    scope: Scope,
    key: SharedString,
    label: SharedString,
    /// Printed in place of the label.
    prints: Option<SharedString>,
    detail: Option<SharedString>,
    about: Option<SharedString>,
    named: Named,
    small: bool,
    off: bool,
    locked: bool,
    busy: bool,
    means: Means,
    press: Option<Press>,
    focus: Option<FocusHandle>,
}

/// The settings both kinds of key take.
pub(crate) trait Cap: Sized {
    fn common(&mut self) -> &mut Common;

    /// A quieter printed line under the name.
    fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.common().detail = detail.map(Into::into);
        self
    }

    /// Printed in place of the label, which a screen reader still hears.
    fn prints(mut self, words: impl Into<SharedString>) -> Self {
        self.common().prints = Some(words.into());
        self
    }

    /// What a screen reader hears after the name.
    fn about(mut self, about: Option<impl Into<SharedString>>) -> Self {
        self.common().about = about.map(Into::into);
        self
    }

    fn beside(mut self) -> Self {
        self.common().named = Named::Beside;
        self
    }

    fn unnamed(mut self) -> Self {
        self.common().named = Named::Not;
        self
    }

    fn small(mut self) -> Self {
        self.common().small = true;
        self
    }

    /// Cannot be used now: dark and dead.
    fn off(mut self, off: bool) -> Self {
        self.common().off = off;
        self
    }

    /// Cannot be pressed for now, its light kept: another intent is in
    /// flight, or the running engine holds it.
    fn locked(mut self, locked: bool) -> Self {
        self.common().locked = locked;
        self
    }

    /// This key's own intent is in flight.
    fn busy(mut self, busy: bool) -> Self {
        self.common().busy = busy;
        self
    }

    fn opens(mut self, open: bool) -> Self {
        self.common().means = Means::Opens(open);
        self
    }

    fn latch(mut self, on: bool) -> Self {
        self.common().means = Means::Latch(on);
        self
    }

    fn tab(mut self, selected: bool) -> Self {
        self.common().means = Means::Tab(selected);
        self
    }

    /// The focus its owner keeps, for one that moves it. A handle asked for
    /// by name is another one in another part.
    fn focus(mut self, handle: &FocusHandle) -> Self {
        self.common().focus = Some(handle.clone());
        self
    }

    fn press(mut self, press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.common().press = Some(std::rc::Rc::new(press));
        self
    }
}

impl Common {
    pub(super) fn new(
        scope: &Scope,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            scope: scope.clone(),
            key: key.into(),
            label: label.into(),
            prints: None,
            detail: None,
            about: None,
            named: Named::default(),
            small: false,
            off: false,
            locked: false,
            busy: false,
            means: Means::default(),
            press: None,
            focus: None,
        }
    }

    /// The button, its part and its print; `rove` when it is one of a row.
    pub(super) fn build(
        mut self,
        part: Div,
        bold: bool,
        rove: Option<(&Rove, usize, &Stop)>,
        window: &mut Window,
        cx: &mut App,
    ) -> Button {
        let scope = &self.scope;
        let group = SharedString::from(format!("{}-group", self.key));
        let handle = match rove {
            Some((rove, index, _)) => rove.handle(index).clone(),
            None => match self.focus.take() {
                Some(handle) => handle,
                None => focus_of(&self.key, window, cx),
            },
        };
        let ring = focus_ring(scope, &handle, 4., scope.px(6.), window);
        let live = !self.off && !self.locked;
        let beside = self.named == Named::Beside;
        let name = self.prints.clone().unwrap_or_else(|| self.label.clone());
        let text = (self.named != Named::Not).then(|| {
            let style = NAMED.weight(if bold { 700 } else { 600 }).inked(bold);
            let ink = scope.palette.ink;
            div()
                .flex()
                .flex_col()
                .min_w(px(0.))
                .gap(px(1.))
                .when(!beside, |it| it.items_center().text_center())
                .child(plain(scope, style, name).id("name").when(live, |it| {
                    it.group_hover(group.clone(), move |it| it.text_color(ink))
                }))
                .children(
                    self.detail
                        .take()
                        .map(|detail| plain(scope, DETAIL, detail)),
                )
        });
        let button = Button::new(ElementId::Name(self.key.clone()))
            .relative()
            .group(group)
            .flex_none()
            .max_w_full()
            .gap(scope.px(if beside { 10. } else { 8. }))
            .when(!beside, |it| it.flex_col())
            .when(beside, |it| it.justify_start())
            .map(|it| {
                if live {
                    it.cursor_pointer()
                } else {
                    it.cursor_default()
                }
            })
            .child(part)
            .children(text)
            .children(ring);
        let button = match rove {
            Some((rove, index, stop)) => rove.bind(button, index, stop),
            None => {
                let button = button
                    .accessibility_label(self.label.clone())
                    .track_focus(&handle)
                    .disabled(!live);
                match self.press.take() {
                    Some(press) if live => {
                        button.on_click(move |event, window, cx| press(event, window, cx))
                    }
                    _ => button,
                }
            }
        };
        let button = match self.about.take() {
            Some(about) => button.aria_description(about),
            None => button,
        };
        match self.means {
            Means::Push => button,
            Means::Opens(open) => button.aria_expanded(open),
            Means::Latch(on) => {
                button.aria_toggled(if on { Toggled::True } else { Toggled::False })
            }
            Means::Tab(selected) => button.role(Role::Tab).aria_selected(selected),
        }
    }
}

// ---------------------------------------------------------------- the illuminated key

#[derive(IntoElement)]
pub(crate) struct IKey {
    pub(super) common: Common,
    tone: Tone,
    lit: bool,
    wait: bool,
    dim: bool,
    down: bool,
    arrow: Option<bool>,
}

impl Cap for IKey {
    fn common(&mut self) -> &mut Common {
        &mut self.common
    }
}

impl IKey {
    pub(crate) fn new(
        scope: &Scope,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            common: Common::new(scope, key, label),
            tone: Tone::White,
            lit: false,
            wait: false,
            dim: false,
            down: false,
            arrow: None,
        }
    }

    /// Its ring's colour.
    pub(crate) fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The state it stands for is on.
    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// What it stands for is still to come: its light blinks slowly.
    pub(crate) fn wait(mut self, wait: bool) -> Self {
        self.wait = wait;
        self
    }

    /// A second, quieter state where it is not lit.
    pub(crate) fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    /// Held in: what it opened stands open.
    pub(crate) fn down(mut self, down: bool) -> Self {
        self.down = down;
        self
    }

    /// An arrow engraved on its actuator, up or down.
    pub(crate) fn arrow(mut self, up: bool) -> Self {
        self.arrow = Some(up);
        self
    }

    pub(super) fn part(&self) -> Div {
        let Common {
            scope,
            key,
            small,
            off,
            busy,
            ..
        } = &self.common;
        let (small, off, busy) = (*small, *off, *busy);
        let palette = scope.palette;
        let d = if small { 24. } else { 36. };
        let bleed = if small { 9. } else { 14. };
        let bezel = |ring: Ring| {
            let svg = drawing(
                "bezel",
                (palette.dark, self.tone.code(), ring, small),
                || bezel_svg(palette, self.tone, ring, small),
            );
            cast(scope, svg, (d, d), bleed)
        };
        let glows = !off && (self.lit || self.wait || busy);
        let actuator = |down: bool| {
            let svg = drawing("actuator", (palette.dark, glows, down, small), || {
                actuator_svg(palette, glows, down, small)
            });
            cast(scope, svg, (d, d), 0.).absolute().inset_0()
        };
        let ring = if !glows && self.dim && !off {
            Ring::Dim
        } else {
            Ring::Dark
        };
        let group = SharedString::from(format!("{key}-group"));
        let live = !off && !self.common.locked;
        div()
            .relative()
            .flex_none()
            .size(scope.px(d))
            .child(bezel(ring))
            .when(glows, |it| {
                let light = bezel(Ring::Lit).absolute().inset_0();
                if busy || self.wait {
                    it.child(div().absolute().inset_0().child(blink(
                        "light",
                        scope.still,
                        !busy,
                        light,
                    )))
                } else {
                    it.child(light)
                }
            })
            .map(|it| {
                if self.down {
                    return it.child(actuator(true));
                }
                it.child(travels(actuator(false), &group, live, false))
                    .child(travels(actuator(true), &group, live, true))
            })
            .when(live && !self.down, |it| {
                let dish = scope.px(d * 0.24);
                it.child(near(&group, 0.36).inset(dish).rounded_full())
            })
            .children(self.arrow.map(|up| {
                let svg = drawing("arrow-key", up, || arrow_svg(up));
                cast(scope, svg, (d, d), 0.)
                    .absolute()
                    .inset_0()
                    .when(off, |it| it.opacity(0.6))
            }))
    }
}

impl RenderOnce for IKey {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = self.part();
        let bold = self.lit && !self.common.off;
        self.common.build(part, bold, None, window, cx)
    }
}

// ---------------------------------------------------------------- the momentary key

#[derive(IntoElement)]
pub(crate) struct MKey {
    common: Common,
    mark: Option<Mark>,
}

impl Cap for MKey {
    fn common(&mut self) -> &mut Common {
        &mut self.common
    }
}

impl MKey {
    pub(crate) fn new(
        scope: &Scope,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            common: Common::new(scope, key, label),
            mark: None,
        }
    }

    pub(crate) fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some(mark);
        self
    }

    fn part(&self) -> Div {
        let Common {
            scope,
            key,
            small,
            off,
            busy,
            locked,
            ..
        } = &self.common;
        let (small, off, busy) = (*small, *off, *busy);
        let palette = scope.palette;
        let (w, h) = if small { (36., 20.) } else { (60., 26.) };
        let cap = |down: bool| {
            let svg = drawing("cap", (palette.dark, small, down, off, self.mark), || {
                cap_svg(palette, (w, h), down, off, self.mark)
            });
            cast(scope, svg, (w, h), 0.).absolute().inset_0()
        };
        let live = !off && !locked;
        let group = SharedString::from(format!("{key}-group"));
        let [top, foot] = palette.slot;
        div()
            .relative()
            .flex_none()
            .w(scope.px(w))
            .h(scope.px(h))
            .rounded(scope.px(4.))
            .bg(linear_gradient(
                180.,
                linear_color_stop(top, 0.),
                linear_color_stop(foot, 1.),
            ))
            .shadow(slot_shadows(palette))
            .map(|it| {
                if busy {
                    return it.child(cap(true));
                }
                it.child(travels(cap(false), &group, live, false))
                    .child(travels(cap(true), &group, live, true))
            })
            .when(live && !busy, |it| {
                let light = if palette.dark { 0.1 } else { 0.34 };
                it.child(
                    near(&group, light)
                        .inset(scope.px(3.))
                        .rounded(scope.px(2.5)),
                )
            })
    }
}

impl RenderOnce for MKey {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = self.part();
        let bold = false;
        self.common.build(part, bold, None, window, cx)
    }
}
