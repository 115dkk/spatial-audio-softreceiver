//! The box's rails (법칙 3 and 4): the jacks on its top edge in the signal's
//! order, and on its foot the face keys, the nameplate, the indicators and the
//! power footswitch, the same on every face.

use gpui_kit::base::{Button, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent, Role, SharedString, Stateful,
    Window, div,
};
use screen_kit::px;
use screen_model::power::{
    Signal, brir_in_use, lit_lanes, power_lamp, power_word, signals, upmix_applied,
};
use screen_model::{Tab, Tone as Meaning};
use ssr_types::app::{Intent, Language, Skin};

use crate::frame::{Columns, open};
use crate::parts::{
    Cap as _, Glow, IKey, LABEL, LedSize, NAME, Type, focus_of, focus_ring, footswitch, jack, led,
    nameplate, near, plain, rule, say, travels,
};
use crate::scope::{Room, Scope};
use crate::theme::Tone;

/// The output device by its jack: small enough for the usual length of a
/// name to stay on one line.
const DEVICE: Type = Type::new(11.25, 500).leading(1.25);

/// The top edge: an input jack per entrance with its LED, and the output.
pub(crate) fn strip(scope: &Scope) -> Div {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let engine = scope
        .is_running()
        .then_some(scope.engine.as_deref())
        .flatten();
    let columns = Columns::of(scope);
    let (side, name, gap) = match scope.room {
        Room::Wide => (40., NAME, 10.),
        Room::Middle => (32., Type::new(13., 700), 8.),
        Room::Narrow => (26., Type::new(12.5, 700), 7.),
    };
    // In a small window the inputs draw together to leave the output its
    // name.
    let cell = if scope.wide() {
        columns.input
    } else {
        scope.width() * 0.71 / 4.
    };
    let lit = lit_lanes(snapshot);
    let states = signals(engine, &lit);
    let inputs = states.into_iter().enumerate().map(|(lane, signal)| {
        let label = t.pedal.lamps.get(lane).copied().unwrap_or(t.asio);
        let (glow, word) = match signal {
            Signal::Sound => (Glow::On, t.pedal.lamp_sound),
            Signal::Idle => (Glow::Dim, t.pedal.lamp_idle),
            Signal::None => (Glow::Off, t.status.no_input),
        };
        div()
            .id(ElementId::Name(format!("jack-{lane}").into()))
            .test_support()
            .role(Role::ListItem)
            .aria_label(label)
            .aria_value(word)
            .flex_none()
            .w(scope.px(cell))
            .flex()
            .items_center()
            .gap(scope.px(gap))
            .child(jack(scope, side))
            .child(
                div()
                    .flex()
                    .items_center()
                    // The name keeps out of the LED's light.
                    .gap(scope.px(8.))
                    .child(plain(scope, name, label).flex_none())
                    .child(led(scope, Tone::Lane(lane as u16), glow, LedSize::Md)),
            )
    });
    let device = snapshot
        .chosen_output
        .as_ref()
        .map_or(t.status.no_output.into(), |it| {
            SharedString::from(it.name.clone())
        });
    let output = div()
        .flex()
        .items_center()
        .min_w(px(0.))
        .gap(scope.px(gap))
        .child(jack(scope, side))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(px(0.))
                .child(say(scope, name, t.status.output))
                .child(
                    DEVICE.set(scope).child(
                        screen_kit::print(device)
                            .at_most(2)
                            .balance()
                            .lip(scope.lip()),
                    ),
                ),
        );
    let list = div()
        .id("jacks")
        .role(Role::List)
        .aria_label(t.pedal.lamps_label)
        .aria_description(t.pedal.lamps_hint)
        .flex()
        .gap(scope.px(columns.gap))
        .children(inputs);
    let (left, right) = scope.margins();
    let row = div()
        .flex()
        .items_center()
        .h(scope.px(if scope.wide() { 46. } else { 48. }))
        .map(|it| {
            if scope.wide() {
                it.child(list)
                    .child(
                        div()
                            .flex_none()
                            .w(scope.px(2. * columns.flow + columns.map)),
                    )
                    .child(output.w(scope.px(columns.out)))
            } else {
                it.child(list.flex_none().gap(px(0.)))
                    .child(output.flex_1())
            }
        });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .pt(scope.px(if scope.wide() { 18. } else { 8. }))
        .pl(scope.px(left))
        .child(row.pr(scope.px(right)))
        .child(
            rule(scope)
                .mt(scope.px(if scope.wide() { 14. } else { 6. }))
                .w(scope.px(scope.width())),
        )
}

/// The power footswitch: on while the engine is off or stopped, off while it
/// runs (`power`). It has no light; the indicator beside it is its state.
pub(crate) fn power(scope: &Scope) -> Switch {
    let t = scope.t;
    let running = scope.is_running();
    let able = open(scope);
    let intent = if running {
        Intent::Disable
    } else {
        Intent::Enable
    };
    let label = match scope.sending.as_deref() {
        Some(Intent::Enable) => t.status.power_turning_on,
        Some(Intent::Disable) => t.status.power_turning_off,
        _ if running => t.common.turn_off,
        _ => t.common.turn_on,
    };
    let lamp = power_lamp(
        &scope.snapshot,
        scope.sending.as_deref(),
        scope.engine.as_deref(),
    );
    Switch {
        scope: scope.clone(),
        label,
        state: if able {
            power_word(t, lamp, &scope.snapshot)
        } else {
            t.status.off
        },
        busy: scope.is_sending(|it| matches!(it, Intent::Enable | Intent::Disable)),
        live: able && !scope.busy(),
        // A dead switch offers nothing, so a band may.
        press: able.then(|| {
            let press: crate::parts::Press = std::rc::Rc::new(scope.sends(intent));
            press
        }),
    }
}

#[derive(IntoElement)]
pub(crate) struct Switch {
    scope: Scope,
    label: &'static str,
    state: &'static str,
    busy: bool,
    live: bool,
    press: Option<crate::parts::Press>,
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let t = scope.t;
        let key = SharedString::new_static("power");
        let handle = focus_of(&key, window, cx);
        let ring = focus_ring(scope, &handle, 3., scope.px(8.), window);
        let width = if scope.wide() { 72. } else { 58. };
        let live = self.live;
        let group = SharedString::new_static("power-group");
        Button::new("power")
            .relative()
            .group(group.clone())
            .flex_col()
            .gap(scope.px(6.))
            .accessibility_label(self.label)
            .aria_description(format!("{}, {}", t.pedal.power, self.state))
            .track_focus(&handle)
            .disabled(!live)
            .map(|it| {
                if live {
                    it.cursor_pointer()
                } else {
                    it.cursor_default()
                }
            })
            .when_some(self.press.filter(|_| live), |it, press| {
                it.on_click(move |event, window, cx| press(event, window, cx))
            })
            .child(div().relative().size(scope.px(width)).map(|it| {
                if self.busy {
                    return it.child(footswitch(scope, width, true));
                }
                let state = |down: bool| {
                    travels(
                        footswitch(scope, width, down).absolute(),
                        &group,
                        live,
                        down,
                    )
                };
                let dome = scope.px(width * 0.27);
                it.child(state(false)).child(state(true)).when(live, |it| {
                    it.child(near(&group, 0.3).inset(dome).rounded_full())
                })
            }))
            .child(plain(scope, LABEL.inked(true), t.pedal.power))
            .children(ring)
    }
}

/// The indicators by the footswitch: 업믹스 while the output in use applies
/// an upmixer, BRIR while the headphones render through a BRIR set, and 켜짐
/// in the power's colour. In setup and after quitting all are dark.
fn indicators(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let able = open(scope);
    let word = |on: bool| if on { t.facts.on } else { t.facts.off };
    let upmix = able && upmix_applied(snapshot);
    let brir = able && brir_in_use(snapshot);
    let power = if able {
        power_lamp(snapshot, scope.sending.as_deref(), scope.engine.as_deref())
    } else {
        Meaning::Off
    };
    let tone = match power {
        Meaning::Warning | Meaning::Busy => Tone::Wait,
        Meaning::Error => Tone::Fault,
        Meaning::On | Meaning::Off => Tone::On,
    };
    let lamp = |id: &'static str, name: &'static str, tone: Tone, on: bool, said: &'static str| {
        div()
            .id(id)
            .test_support()
            .role(Role::ListItem)
            .aria_label(name)
            .aria_value(said)
            .flex()
            .flex_col()
            .items_center()
            .gap(scope.px(6.))
            .min_w(scope.px(24.))
            .child(plain(scope, LABEL, name))
            .child(led(scope, tone, Glow::lit(on), LedSize::Lg))
    };
    div()
        .id("indicators")
        .role(Role::List)
        .aria_label(t.pedal.indicators)
        .flex_none()
        .flex()
        .gap(scope.px(if scope.room == Room::Narrow { 10. } else { 16. }))
        .pb(scope.px(10.))
        .child(lamp(
            "lamp-upmix",
            t.pedal.upmix_lamp,
            Tone::On,
            upmix,
            word(upmix),
        ))
        .child(lamp(
            "lamp-brir",
            t.pedal.brir_lamp,
            Tone::On,
            brir,
            word(brir),
        ))
        .child(lamp(
            "lamp-power",
            t.status.on,
            tone,
            power != Meaning::Off,
            power_word(t, power, snapshot),
        ))
        // It is on every face, so only a change is news.
        .child(scope.told("power-word", power_word(t, power, snapshot)))
}

pub(crate) fn tab_name(scope: &Scope, tab: Tab) -> &'static str {
    let nav = &scope.t.nav;
    match tab {
        Tab::Status => nav.status,
        Tab::Profile => nav.profile,
        Tab::Upmix => nav.upmix,
        Tab::Settings => nav.settings,
    }
}

/// The four face keys and, apart from them, the manual's.
#[derive(IntoElement)]
struct Keys(Scope);

impl RenderOnce for Keys {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.0;
        let t = scope.t;
        let able = open(scope);
        let handles: Vec<FocusHandle> = Tab::ALL
            .iter()
            .map(|tab| focus_of(&format!("nav-{}", tab.name()).into(), window, cx))
            .collect();
        let narrow = scope.room == Room::Narrow;
        let gap = scope.px(if narrow { 10. } else { 20. });
        let width = scope.px(if narrow { 42. } else { 38. });
        let faces = Tab::ALL.into_iter().zip(&handles).map(|(tab, handle)| {
            let selected = able && scope.view.tab == tab;
            div().min_w(width).flex().justify_center().child(
                IKey::new(scope, format!("nav-{}", tab.name()), tab_name(scope, tab))
                    .tab(selected)
                    .lit(selected)
                    .off(!able)
                    .focus(handle)
                    .press(scope.sets(move |view| view.tab = tab)),
            )
        });
        let faces: Vec<_> = faces.collect();
        let list = div()
            .id("faces")
            .role(Role::TabList)
            .aria_label(t.nav.label)
            .flex()
            .items_start()
            .gap(gap)
            // The arrows walk the keys and choose nothing; Enter does.
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(at) = handles.iter().position(|it| it.is_focused(window)) else {
                    return;
                };
                let to = match event.keystroke.key.as_str() {
                    "right" => (at + 1) % handles.len(),
                    "left" => (at + handles.len() - 1) % handles.len(),
                    "home" => 0,
                    "end" => handles.len() - 1,
                    _ => return,
                };
                cx.stop_propagation();
                window.focus(&handles[to], cx);
                window.refresh();
            })
            .children(faces);
        div()
            .flex_none()
            .flex()
            .items_start()
            .gap(gap)
            .child(list)
            .child(
                div()
                    .flex_none()
                    .w(px(1.))
                    .h(scope.px(58.))
                    .bg(scope.palette.rule),
            )
            .child(
                div().min_w(width).flex().justify_center().child(
                    // Setup's faces print everything they have, and the
                    // closing face has no parts.
                    IKey::new(scope, "manual", t.pedal.manual)
                        .latch(scope.manual)
                        .lit(scope.manual)
                        .off(!able)
                        .press(scope.turns(|pedal, _| pedal.manual = !pedal.manual)),
                ),
            )
    }
}

pub(crate) fn foot(scope: &Scope, power: Switch) -> Div {
    let (left, _) = scope.margins();
    let narrow = scope.room == Room::Narrow;
    // The maker's name is English on every plate; the Korean one also
    // carries the product's Korean name.
    let brand = ssr_i18n::screen_text(Language::En, Skin::Pedal)
        .names
        .product;
    let own = scope.t.names.product;
    // From this width on, the middle of the box is clear of the keys.
    let middle = scope.size.0 >= 920.;
    let size = if middle { scope.room } else { Room::Narrow };
    let plate = nameplate(scope, brand, (own != brand).then_some(own), size)
        .id("nameplate")
        .test_support();
    let row = div()
        .flex_none()
        .relative()
        .flex()
        .items_end()
        .justify_between()
        .gap(scope.px(12.))
        .pt(scope.px(if scope.wide() { 12. } else { 8. }))
        .pb(scope.px(if scope.wide() { 18. } else { 12. }))
        .pl(scope.px(left))
        .pr(scope.px(if scope.wide() { 38. } else { 26. }))
        .child(Keys(scope.clone()));
    let end = div()
        .flex_none()
        .flex()
        .items_end()
        .gap(scope.px(if narrow { 12. } else { 18. }))
        .child(indicators(scope))
        .child(power);
    if !middle {
        return row
            .child(div().flex_none().pb(scope.px(14.)).child(plate))
            .child(end);
    }
    // In the middle of the box, whatever stands left and right of it.
    row.child(end).child(
        div()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .bottom(scope.px(if scope.wide() { 26. } else { 20. }))
            .flex()
            .justify_center()
            .child(plate),
    )
}
