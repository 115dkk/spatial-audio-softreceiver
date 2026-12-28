//! The sidebar: the pages, the sections of the open one, and the engine at a
//! glance.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Button, FocusTrapElement as _, ScrollBounce};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, MouseButton, Role, SharedString, Window, deferred, div};
use screen_kit::{print, px, viewport};
use screen_model::Tab;
use screen_model::power::power_state;
use ssr_types::app::Phase;

use crate::console::scrollbar;
use crate::controls::Type;
use crate::draw::{Draw, Section};
use crate::glyph::Icon;
use crate::shell::page_name;
use crate::theme::{CAPTION, INNER, SOFT};

/// Lower than this, there is no room for a trim's whole card.
const SHORT: f32 = 900.;
/// Lower than this, the engine's card is its first line alone: the health
/// line and the settings say the rest, and the pages need the room.
const LOW: f32 = 600.;
/// The same where a trim's card takes some of it.
const LOW_WITH_CARD: f32 = 700.;

/// The product's mark, the shape of the app's icon, in ink.
fn mark(d: &Draw) -> impl IntoElement {
    let (tile, glyph) = (crate::theme::css(d.p.ink), crate::theme::css(d.p.on_ink));
    screen_kit::art(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><rect width="1024" height="1024" rx="220" fill="{tile}"/><g fill="none" stroke="{glyph}" stroke-width="82" stroke-linejoin="round"><path d="M349 272H285L180 352V672L285 752H349"/><path d="M675 272H739L844 352V672L739 752H675"/></g><g fill="{glyph}"><rect x="338" y="428" width="80" height="168" rx="40"/><rect x="466" y="352" width="92" height="320" rx="46"/><rect x="606" y="428" width="80" height="168" rx="40"/></g></svg>"#
        ),
        px(24.),
        px(24.),
    )
}

/// `here` is the item of the page the reader is at.
pub(crate) fn sidebar(
    d: &Draw,
    sections: &[Section],
    here: usize,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let p = &d.p;
    let t = d.t;
    let phase = &d.snapshot.phase;
    let height = viewport(window).height;
    let short = height < SHORT;
    let brand = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .h(px(32.))
        .px(px(8.))
        .child(mark(d))
        .child(div().min_w_0().strong().child(print(t.names.product)))
        .children(d.trim.beside_brand(d.frame, short));
    let list: Vec<AnyElement> = match phase {
        Phase::Quit => Vec::new(),
        Phase::Setup(_) => vec![
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(36.))
                .px(px(10.))
                .rounded(px(SOFT))
                .bg(p.raised)
                .child(Icon::Setup.draw(p.text, px(16.)))
                .child(print(t.wizard.heading))
                .into_any_element(),
            subnav(d, sections, here).into_any_element(),
        ],
        _ => Tab::ALL
            .into_iter()
            .flat_map(|tab| {
                let current = d.view.tab == tab;
                [
                    Some(page_item(d, tab, current)),
                    current.then(|| subnav(d, sections, here).into_any_element()),
                ]
            })
            .flatten()
            .collect(),
    };
    let card = d.trim.over_engine_card(d.frame, short, window, cx);
    let low = height < if card.is_some() { LOW_WITH_CARD } else { LOW };
    div()
        .flex()
        .flex_col()
        .h_full()
        .gap(px(if short { 10. } else { 14. }))
        .p(px(12.))
        .bg(p.surface)
        .child(brand)
        .children(d.trim.under_brand(d.frame, window, cx))
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                // Room for the focus ring, which the scroll area would cut.
                .m(px(-4.))
                // It brings the item the keyboard goes to into sight.
                .child(ScrollBounce::new(
                    "pages-edge",
                    &d.state.side_scroll,
                    div()
                        .id("pages")
                        .role(Role::Navigation)
                        .aria_label(t.nav.label)
                        .flex()
                        .flex_col()
                        .size_full()
                        .gap(px(2.))
                        .p(px(4.))
                        .overflow_y_scroll()
                        .track_scroll(&d.state.side_scroll)
                        .children(list),
                ))
                .child(scrollbar(&d.state.side_scroll, p)),
        )
        .children(card)
        .child(engine_card(d, low))
        .children(version(d))
}

fn page_item(d: &Draw, tab: Tab, current: bool) -> AnyElement {
    let p = &d.p;
    let t = d.t;
    let name = page_name(t, tab);
    let key = format!("nav-{}", tab.name());
    let run = d.turns(move |console, window, cx| console.go(tab, None, window, cx));
    let errors = d.errors.len();
    let update = d.view.update.as_ref().is_some_and(|it| it.ready.is_some());
    let waiting: Option<(String, Div)> = match tab {
        // What waits on the page.
        Tab::Status if errors > 0 => Some((
            (t.console.issues)(&errors),
            div()
                .min_w(px(20.))
                .h(px(20.))
                .px(px(6.))
                .rounded_full()
                .bg(p.crit.fill)
                .text_color(p.crit.ink)
                .text_size(px(12.))
                .line_height(px(20.))
                .strong()
                .figures()
                .text_center()
                .child(print(errors.to_string()).quiet()),
        )),
        Tab::Settings if update => Some((
            t.console.update_ready.to_owned(),
            div().mr(px(6.)).size(px(8.)).rounded_full().bg(p.here),
        )),
        _ => None,
    };
    let label = match &waiting {
        Some((words, _)) => format!("{name}, {words}"),
        None => name.to_owned(),
    };
    let ink = if current { p.text } else { p.text_2 };
    let button = Button::new(SharedString::from(key.clone()))
        .accessibility_label(label)
        .role(Role::Link)
        .on_click(move |_, window, cx| run(window, cx))
        .aria_selected(current)
        .relative()
        .flex_none()
        .justify_start()
        .gap(px(10.))
        .h(px(36.))
        .px(px(10.))
        .rounded(px(SOFT))
        .text_color(ink)
        .line_height(px(21.))
        .cursor_pointer()
        .hover(|style| style.bg(p.raised).text_color(p.text))
        .active(|style| style.bg(p.line))
        .focus_visible(|style| style.shadow(p.ring()))
        .when(current, |this| {
            this.bg(p.raised).child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(10.))
                    .w(px(3.))
                    .h(px(16.))
                    .rounded_full()
                    .bg(p.here),
            )
        })
        .child(Icon::Page(tab).draw(ink, px(16.)))
        .child(div().flex_1().min_w_0().child(print(name).quiet()))
        .children(d.trim.chip(&key, d.frame))
        .children(waiting.map(|(_, sign)| sign.flex_none()));
    d.grouped(t.nav.label, || {
        let run = d.turns(move |console, window, cx| console.go(tab, None, window, cx));
        d.command(
            format!("go-{}", tab.name()),
            (t.console.go_to)(&name),
            None,
            current.then(|| t.console.current.into()),
            run,
        );
    });
    button.into_any_element()
}

/// The open page's sections, along a rail that is inked where the reader is.
fn subnav(d: &Draw, sections: &[Section], here: usize) -> Div {
    let p = &d.p;
    div()
        .flex()
        .flex_col()
        .flex_none()
        .relative()
        .ml(px(17.))
        .mt(px(4.))
        .mb(px(8.))
        // A border would lie over the inked part of the rail.
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(1.))
                .h_full()
                .bg(p.line_strong),
        )
        .children(sections.iter().map(|section| {
            let current = section.item == here;
            let id = section.id.clone();
            let run = d.turns(move |console, window, cx| console.jump(&id, window, cx));
            Button::new(SharedString::from(format!("nav-{}", section.id)))
                .accessibility_label(section.label.clone())
                .role(Role::Link)
                .on_click(move |_, window, cx| run(window, cx))
                .aria_selected(current)
                .relative()
                .justify_start()
                .ml(px(7.))
                .min_h(px(28.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(6.))
                .text_size(px(CAPTION))
                .line_height(px(20.))
                .text_color(if current { p.text } else { p.text_2 })
                .cursor_pointer()
                .hover(|style| style.bg(p.raised).text_color(p.text))
                .active(|style| style.bg(p.line))
                .focus_visible(|style| style.shadow(p.ring()))
                .when(current, |this| {
                    this.strong().child(
                        div()
                            .absolute()
                            .left(px(-8.))
                            .top(px(6.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded_full()
                            .bg(p.here),
                    )
                })
                // Another skin's words may take a second line.
                .child(
                    div()
                        .min_w_0()
                        .child(print(section.label.clone()).at_most(2).quiet()),
                )
        }))
}

/// The engine at a glance, on every page.
fn engine_card(d: &Draw, low: bool) -> AnyElement {
    let p = &d.p;
    let t = d.t;
    let snapshot = &d.snapshot;
    let power = power_state(t, snapshot, d.sending.as_deref());
    let device = snapshot
        .chosen_output
        .as_ref()
        .map_or(t.status.no_output, |output| output.name.as_str())
        .to_owned();
    let computer = snapshot
        .platform
        .as_ref()
        .map(|platform| platform.computer_name.as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(t.settings.platform)
        .to_owned();
    let line = |label: &'static str, value: AnyElement| {
        div()
            .flex()
            .justify_between()
            .gap(px(8.))
            .child(div().flex_none().text_color(p.text_2).child(print(label)))
            // Another skin's words may take a second line.
            .child(div().min_w_0().child(value))
    };
    div()
        .id("engine")
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(4.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(INNER))
        .border(px(1.))
        .border_color(p.line)
        .bg(p.bg)
        .caption()
        .child(line(
            t.console.engine,
            div()
                .flex()
                .items_start()
                .gap(px(6.))
                .child(
                    // Halfway up the first line.
                    div()
                        .flex_none()
                        .mt(px(5.5))
                        .size(px(8.))
                        .rounded_full()
                        .bg(p.tone(power.tone).ink),
                )
                .child(div().min_w_0().strong().child(print(power.label)))
                .into_any_element(),
        ))
        .when(low, |this| this.py(px(7.)))
        .children((!low).then(|| {
            line(
                t.console.computer,
                div()
                    .id("computer")
                    .test_support()
                    .child(print(computer).at_most(2))
                    .into_any_element(),
            )
        }))
        .children((!low).then(|| {
            div()
                .pt(px(6.))
                .mt(px(2.))
                .border_t(px(1.))
                .border_color(p.line)
                .text_color(p.text_2)
                .child(print(device).at_most(2))
        }))
        .into_any_element()
}

/// The running version, and beside it that another is downloaded.
fn version(d: &Draw) -> Option<impl IntoElement> {
    let update = d.view.update.as_ref()?;
    let p = &d.p;
    Some(
        div()
            .id("version")
            .test_support()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .caption()
            .figures()
            .text_color(p.text_2)
            .child(print((d.t.console.version)(&update.current)))
            .children(update.ready.is_some().then(|| {
                d.tag(d.t.console.update_ready)
                    .rounded_full()
                    .text_color(p.text)
            })),
    )
}

/// The sidebar over the page in a narrow window, and what is behind it.
pub(crate) fn drawer(d: &Draw, side: Div) -> AnyElement {
    let p = &d.p;
    let close = d.turns(|console, window, cx| console.set_menu(false, window, cx));
    let drawer = div()
        .absolute()
        .inset_0()
        .child(
            div()
                .id("scrim")
                .absolute()
                .inset_0()
                .occlude()
                .bg(p.scrim)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| close(window, cx)),
        )
        .child(
            div()
                .id("cn-side")
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(px(280.))
                .occlude()
                .shadow(p.lift.clone())
                .track_focus(&d.state.side_focus)
                .focus_trap("cn-side", &d.state.side_focus)
                .child(side),
        );
    // Over the sounds on the map too.
    deferred(drawer).into_any_element()
}
