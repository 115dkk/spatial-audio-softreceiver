//! Around the page: the top bar, and the lines that come before every page,
//! health first (law 1).

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FocusHandle, Role, SharedString, Window, div};
use screen_kit::{Announce, print, px};
use screen_model::banner::{self, BannerAction};
use screen_model::health::{HealthAction, health};
use screen_model::{Tab, Text, Tone};
use ssr_types::app::{Intent, Phase};

use crate::controls::Type;
use crate::draw::{Draw, from_click};
use crate::glyph::{Icon, tone_glyph};
use crate::theme::{CAPTION, CONTROL, HEAD, PANEL, SOFT};

/// The sidebar's width where it stands beside the page.
pub(crate) const SIDE: f32 = 232.;
/// Narrower than this, the sidebar opens over the page from a menu button.
pub(crate) const NARROW: f32 = 900.;
pub(crate) fn page_name(t: &Text, tab: Tab) -> &'static str {
    match tab {
        Tab::Status => t.console.overview,
        Tab::Profile => t.profile.title,
        Tab::Upmix => t.upmix.title,
        Tab::Settings => t.settings.title,
    }
}

pub(crate) fn topbar(
    d: &Draw,
    title: &'static str,
    power: Option<AnyElement>,
    narrow: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let p = &d.p;
    let t = d.t;
    let square = || {
        div()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.))
            .bg(p.surface)
    };
    let menu = narrow.then(|| {
        let open = d.state.menu_open;
        let run = d.turns(move |console, window, cx| console.set_menu(!open, window, cx));
        Button::new("cn-menu")
            .accessibility_label(t.console.menu)
            .aria_expanded(open)
            .on_click(move |_, window, cx| run(window, cx))
            .flex_none()
            .size(px(36.))
            .rounded(px(SOFT))
            .border(px(1.))
            .border_color(p.control)
            .cursor_pointer()
            .hover(|style| style.bg(p.raised))
            .active(|style| style.bg(p.line))
            .focus_visible(|style| style.shadow(p.ring()))
            .child(
                square()
                    .bg(gpui_kit::transparent_black())
                    .child(Icon::Menu.draw(p.text, px(16.))),
            )
    });
    let search = (d.snapshot.phase != Phase::Quit).then(|| {
        let run = d.turns(|console, window, cx| console.open_finder(window, cx));
        // The edge is a background, so a trim can run a gradient along it.
        Button::new("cn-palette")
            .accessibility_label(t.console.palette_open)
            .aria_keyshortcuts("Control+K")
            .on_click(move |_, window, cx| run(window, cx))
            .flex_none()
            .relative()
            .p(px(1.))
            .rounded(px(SOFT))
            .bg(p.search_edge)
            .cursor_pointer()
            .focus_visible(|style| style.shadow(p.ring()))
            .children(d.trim.search_edge(d.frame))
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(34.))
                    .when(!narrow, |this| this.w(d.trim.search_width(d.frame)))
                    .pl(px(12.))
                    .pr(px(7.))
                    .rounded(px(7.))
                    .bg(p.surface)
                    .hover(|style| style.bg(p.raised))
                    .text_color(p.text_2)
                    .child(Icon::Search.draw(p.text_2, px(16.)))
                    .when(!narrow, |this| {
                        this.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(print(t.console.palette_open).one_line().quiet()),
                        )
                    })
                    .child(keycap(d, "Ctrl K")),
            )
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(if narrow { 8. } else { 12. }))
        .h(px(56.))
        .px(px(if narrow { 16. } else { 24. }))
        .border_b(px(1.))
        .border_color(p.line)
        .bg(p.bg)
        .children(menu)
        .child(
            div()
                .id("title")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(title)
                .flex_1()
                .min_w_0()
                .strong()
                .text_size(px(if narrow { 18. } else { 22. }))
                .line_height(px(28.))
                .child(print(title).one_line().quiet()),
        )
        .children(search)
        .children(if narrow {
            None
        } else {
            d.trim.header_extras(d.frame, window, cx)
        })
        .children(power)
}

/// The name of a key, as the key says it.
pub(crate) fn keycap(d: &Draw, key: &'static str) -> Div {
    let p = &d.p;
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(5.))
        .border(px(1.))
        .border_color(p.line_strong)
        .bg(p.raised)
        .text_color(p.text_2)
        .text_size(px(12.))
        .line_height(px(20.))
        .child(print(key).quiet())
}

pub(crate) fn power(d: &Draw) -> AnyElement {
    let t = d.t;
    let on = d.is_running();
    d.grouped(t.console.engine, || {
        let (label, intent, waiting) = if on {
            (
                t.common.turn_off,
                Intent::Disable,
                t.status.power_turning_off,
            )
        } else {
            (t.common.turn_on, Intent::Enable, t.status.power_turning_on)
        };
        d.act("power", label, intent)
            .ink()
            .waiting_in_place(waiting)
            .at_least(88.)
            .draw()
    })
}

/// The first line of every page: how the engine, the driver and the output
/// are, in one sentence and one colour, and what to do about it.
pub(crate) fn health_line(d: &Draw) -> AnyElement {
    let p = &d.p;
    let state = health(d.frame);
    let tint = p.tone(state.tone);
    let loud = matches!(state.tone, Tone::Warning | Tone::Error);
    let control = d.grouped(d.t.console.health_label, || match state.action? {
        // Where the page offers it already, one control is enough.
        HealthAction::Intent { intent, .. } if d.offers(&intent) => None,
        HealthAction::Intent { intent, label } => {
            Some(d.act("health-action", label, intent).draw())
        }
        HealthAction::ChooseOutput { label } => Some(choose_output(d, "health-action", label)),
        // The reader is there already.
        HealthAction::Go {
            tab, section: None, ..
        } if tab == d.view.tab => None,
        HealthAction::Go {
            tab,
            section,
            label,
        } => {
            let run = d.turns(move |console, window, cx| console.go(tab, section, window, cx));
            Some(d.press("health-action", label, run).any_time().draw())
        }
    });
    let wraps = d.room.width < 520.;
    div()
        .id("health")
        .test_support()
        .role(Role::Status)
        .aria_label(d.t.console.health_label)
        .flex()
        .when(wraps, |this| this.flex_col())
        .when(!wraps, |this| this.items_center())
        .gap(px(12.))
        .px(px(EDGE))
        .py(px(14.))
        .rounded(px(PANEL))
        .border(px(1.))
        .border_color(if loud { tint.ink.opacity(0.45) } else { p.line })
        .bg(p.surface)
        .shadow(p.shadow.clone())
        .child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .min_w_0()
                .gap(px(AFTER))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(MARK))
                        .rounded_full()
                        .bg(tint.fill)
                        .child(tone_glyph(state.tone, tint.ink, px(18.))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .strong()
                                .text_size(px(HEAD))
                                .line_height(px(23.))
                                .child(print(state.title).announced(Announce::Polite)),
                        )
                        .children(
                            state
                                .detail
                                .map(|detail| div().text_color(p.text_2).child(print(detail))),
                        ),
                ),
        )
        .children(control.map(|control| div().flex_none().child(control)))
        .into_any_element()
}

/// The lines before a page begin alike: a mark in this much room, then words.
const EDGE: f32 = 16.;
const MARK: f32 = 36.;
const AFTER: f32 = 14.;

/// A mark on its line's first row of words, under the health line's.
fn mark(glyph: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(MARK))
        .h(px(21.))
        .child(glyph)
}

/// Goes to the output list, opening it on the overview.
fn choose_output(d: &Draw, key: impl Into<SharedString>, label: &'static str) -> AnyElement {
    let console = d.console.clone();
    let choose = from_click(d.frame.does(|screen, cx| screen.choose_output(cx)));
    // The first run has the list in its step.
    let list = if d.is_setup() {
        "cn-sec-step"
    } else {
        "cn-sec-output"
    };
    d.press(
        key,
        label,
        std::rc::Rc::new(move |window, cx| {
            choose(window, cx);
            console.update(cx, |console, cx| console.jump(list, window, cx));
        }),
    )
    .any_time()
    .draw()
}

/// What went wrong, in the supervisor's words, a refusal first.
pub(crate) fn bands(d: &Draw) -> Option<AnyElement> {
    if d.errors.is_empty() {
        return None;
    }
    let p = &d.p;
    let bands = d.errors.iter().map(|error| {
        let shown = banner::band(d.frame, error, |intent| d.offers(intent));
        let tint = p.tone(shown.tone);
        let close = |key: String, label: &'static str| {
            let error = error.error.clone();
            let run = from_click(d.frame.does(move |screen, cx| screen.dismiss(&error, cx)));
            d.press(key, label, run).any_time().quiet().draw()
        };
        // A refusal comes over the supervisor's error, and either may go first.
        // Both keep their names: under another a message would be a new text,
        // announced again, and a button would lose the keyboard.
        let second = !error.kept && d.snapshot.error.is_some();
        let (id, key) = if second {
            ("error-band-1", "banner-1")
        } else {
            ("error-band", "banner-0")
        };
        let controls = d.grouped(d.t.banner.error_label, || {
            let act = match &shown.action {
                BannerAction::Intent { intent, label } => {
                    Some(d.act(key, *label, intent.clone()).draw())
                }
                BannerAction::ChooseOutput { label } => Some(choose_output(d, key, label)),
                BannerAction::Dismiss { label } => Some(close(key.to_owned(), label)),
                BannerAction::Nothing => None,
            };
            let extra = (shown.dismissible
                && !matches!(shown.action, BannerAction::Dismiss { .. }))
            .then(|| close(format!("{key}-close"), d.t.banner.dismiss));
            [act, extra].into_iter().flatten().collect::<Vec<_>>()
        });
        div()
            .id(id)
            .test_support()
            .role(Role::Alert)
            .aria_label(d.t.banner.error_label)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .px(px(EDGE))
            .py(px(10.))
            .rounded(px(PANEL))
            .border(px(1.))
            .border_color(tint.ink.opacity(0.45))
            .bg(tint.fill)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(260.))
                    .gap(px(AFTER))
                    .child(mark(tone_glyph(shown.tone, tint.ink, px(18.))))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap(px(2.))
                            .child(print(shown.message.to_owned()).announced(Announce::Assertive))
                            .children(shown.hint.map(|hint| {
                                div()
                                    .id("hint")
                                    .text_size(px(CAPTION))
                                    .text_color(p.text_2)
                                    .child(print(hint).announced(Announce::Polite))
                            })),
                    ),
            )
            .children((!controls.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .min_h(px(CONTROL))
                    .gap(px(12.))
                    .children(controls)
            }))
    });
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(bands.collect::<Vec<_>>())
            .into_any_element(),
    )
}

/// What the supervisor did, such as connecting again.
pub(crate) fn notes(d: &Draw) -> Option<AnyElement> {
    if d.snapshot.notes.is_empty() {
        return None;
    }
    let p = &d.p;
    let notes = &d.snapshot.notes;
    Some(
        div()
            .id("notes")
            .role(Role::List)
            .aria_label(d.t.banner.notes_label)
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(notes.iter().enumerate().map(|(at, note)| {
                // By its words, not its place: one before it may come or go.
                // The same words may be there twice.
                let same = notes.iter().take(at).filter(|it| *it == note).count();
                div()
                    .id((SharedString::from(note.clone()), same))
                    .flex()
                    .gap(px(AFTER))
                    // With the border of the lines above.
                    .px(px(EDGE) + px(1.))
                    .text_color(p.text_2)
                    .child(mark(Icon::Info.draw(p.text_2, px(18.))))
                    .child(
                        div()
                            .min_w_0()
                            .child(print(note.clone()).announced(Announce::Polite)),
                    )
            }))
            .into_any_element(),
    )
}

/// Past the sidebar and the top bar in one step, for a keyboard: the first
/// stop of the window, and, only while the keyboard is on it, its words over
/// what is drawn after it.
pub(crate) fn skip(
    d: &Draw,
    focus: &FocusHandle,
    main: &FocusHandle,
    window: &Window,
) -> (AnyElement, Option<AnyElement>) {
    let p = &d.p;
    let place = |it: Div| it.absolute().top(px(12.)).left(px(12.));
    let main = main.clone();
    let stop = Button::new("cn-skip")
        .track_focus(focus)
        .accessibility_label(d.t.console.skip)
        .on_click(move |_, window, cx| window.focus(&main, cx))
        .size(px(1.));
    let words = focus.is_focused(window).then(|| {
        place(div())
            .id("cn-skip-words")
            .test_support()
            .flex()
            .items_center()
            .h(px(CONTROL))
            .px(px(14.))
            .rounded(px(SOFT))
            .bg(p.ink)
            .text_color(p.on_ink)
            .strong()
            .shadow(p.ring())
            .child(print(d.t.console.skip).quiet())
            .into_any_element()
    });
    (place(div()).child(stop).into_any_element(), words)
}
