//! The upmix page (ADR 0035): every input's upmixer in one table, whether
//! each kind of output applies them, and for each input its choice and its
//! VST plugin.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Popup, Radio, RadioGroup};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Role, SharedString, Window, div};
use screen_kit::{print, px};
use screen_model::format::one_decimal;
use screen_model::profile::{kind_name, show_upmix_apply};
use screen_model::status::endpoint_name;
use screen_model::upmix::{
    choice_name, choices, delay_hint, editor_open, format_name, plugin_dialog, sending_for,
    upmix_state,
};
use ssr_i18n::supervisor;
use ssr_types::app::{
    EndpointUpmixView, Intent, PluginChoice, ProfileKind, UpmixerChoice, UpmixerSetting,
};

use crate::console::OWN_ARROWS;
use crate::controls::{Type, actions};
use crate::draw::Draw;
use crate::glyph::{Icon, spinner};
use crate::parts::{Col, Grid, Items, Line, cell, is_sentence, stack};
use crate::profile_page::applies_toggle;
use crate::theme::{INNER, MEASURE};
use crate::tip::plate;

/// The sidebar's names of the inputs' sections.
const SECTIONS: [&str; 4] = ["upmix-0", "upmix-1", "upmix-2", "upmix-3"];

pub(crate) fn page(d: &Draw, window: &mut Window, _: &mut App) -> Items {
    let endpoints = &d.snapshot.upmix.endpoints;
    std::iter::once(all(d, window))
        .chain(
            endpoints
                .iter()
                .enumerate()
                .map(|(at, view)| input(d, at + 1, view)),
        )
        .collect()
}

fn all(d: &Draw, window: &Window) -> AnyElement {
    let t = d.t;
    let u = &t.upmix;
    d.grouped(u.title, || {
        let applies = show_upmix_apply(&d.snapshot).then(|| {
            let what = t.profile.upmix_apply;
            let kinds = [ProfileKind::Headphones, ProfileKind::Speakers]
                .map(|kind| applies_toggle(d, kind, kind_name(t, kind), Some(what)));
            d.form()
                .row(
                    what,
                    [
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(px(32.))
                            .children(kinds)
                            .into_any_element(),
                        d.hint(t.profile.upmix_apply_hint).into_any_element(),
                    ],
                )
                .draw()
                .pt(px(4.))
        });
        d.panel("upmix-all", t.console.upmix_all, 0)
            .beside(info(d, window))
            .lead(u.intro)
            .child(summary(d))
            .children(applies)
            .draw()
    })
}

/// What the upmixers do not touch, on a small (i): shown while the pointer or
/// the keyboard is on it. A press gives it the keyboard, so it stays.
fn info(d: &Draw, window: &Window) -> AnyElement {
    let p = &d.p;
    let u = &d.t.upmix;
    let focus = &d.state.tip_focus;
    let shown = d.state.shows_tip(window);
    let show = d.turns(|console, _, _| console.state.tip_closed = false);
    let hover = d.console.clone();
    let button = gpui_kit::base::Button::new("upmix-info")
        .track_focus(focus)
        .accessibility_label(format!("{}: {}", u.info_label, u.info_tip))
        .aria_expanded(shown)
        .on_click(move |_, window, cx| show(window, cx))
        .on_hover(move |over, _, cx| {
            let over = *over;
            hover.update(cx, |console, cx| {
                console.state.tip_hovered = over;
                cx.notify();
            });
        })
        .flex_none()
        .size(px(24.))
        .rounded_full()
        .cursor_pointer()
        .hover(|style| style.bg(p.raised))
        .focus_visible(|style| style.shadow(p.ring()))
        .child(Icon::Info.draw(p.text_2, px(16.)));
    Popup::new("upmix-info-popup", button)
        .flex_none()
        .offset(px(6.))
        .when(shown, |this| {
            this.content(
                plate(p, u.info_tip.into())
                    .id("upmix-info-tip")
                    .test_support()
                    .role(Role::Tooltip)
                    .aria_label(u.info_tip),
            )
        })
        .into_any_element()
}

fn summary(d: &Draw) -> AnyElement {
    let t = d.t;
    let u = &t.upmix;
    let wide = d.room.width >= 800.;
    let rows = d.snapshot.upmix.endpoints.iter().map(|view| {
        let on = view.effective != UpmixerChoice::Off;
        let name = d
            .lane_name(view.endpoint, endpoint_name(t, view.endpoint))
            .min_h(px(22.))
            .into_any_element();
        let choice = stack(
            [
                Some(cell(choice_name(t, view.effective))),
                view.choice
                    .is_none()
                    .then(|| d.hint(u.default_note).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        );
        let state = div()
            .flex()
            .child(d.word(&upmix_state(d.t, &d.snapshot, view, false)))
            .into_any_element();
        let delay = view
            .latency_ms
            .filter(|_| on)
            .map(|ms| format!("{}\u{a0}{}", one_decimal(ms), t.meters.ms));
        let outputs = (!view.outputs.is_empty()).then(|| view.outputs.join(" "));
        let plugin = view.plugin.as_ref().map(|plugin| plugin.name.clone());
        if wide {
            return Line::of([
                name,
                choice,
                state,
                d.maybe(delay),
                d.maybe(outputs),
                d.maybe(plugin),
            ]);
        }
        let named = |label: &str, value: Option<String>| {
            value.map(|value| d.hint(format!("{label} {value}")).into_any_element())
        };
        Line::of([
            name,
            stack(
                [
                    Some(choice),
                    named(u.plugin_title, plugin),
                    named(t.console.delay, delay),
                    named(t.console.upmix_outputs, outputs),
                ]
                .into_iter()
                .flatten(),
            ),
            state,
        ])
    });
    let (cols, head): (Vec<Col>, Vec<SharedString>) = if wide {
        (
            vec![
                Col::Share(1.8),
                Col::Share(1.),
                Col::Share(1.7),
                Col::Figures(88.),
                Col::Share(1.1),
                Col::Share(1.2),
            ],
            vec![
                t.status.entrances.into(),
                u.choice_label.into(),
                t.status.state_label.into(),
                t.console.delay.into(),
                t.console.upmix_outputs.into(),
                u.plugin_title.into(),
            ],
        )
    } else {
        (
            vec![Col::Share(1.2), Col::Share(1.2), Col::Share(1.1)],
            vec![
                t.status.entrances.into(),
                u.choice_label.into(),
                t.status.state_label.into(),
            ],
        )
    };
    d.grid(Grid {
        id: "upmix-summary",
        label: t.console.upmix_all.into(),
        cols,
        head,
        rows: rows.collect(),
    })
}

fn input(d: &Draw, item: usize, view: &EndpointUpmixView) -> AnyElement {
    let t = d.t;
    let name = endpoint_name(t, view.endpoint);
    let purpose = t
        .endpoints
        .get(usize::from(view.endpoint))
        .map_or("", |endpoint| endpoint.purpose);
    let id = SECTIONS[usize::from(view.endpoint).min(SECTIONS.len() - 1)];
    d.grouped(name.clone(), || {
        let state = upmix_state(t, &d.snapshot, view, true);
        let shown = d.word(&state);
        let (aside, under) = if is_sentence(&state) {
            (None, Some(shown))
        } else {
            (Some(shown), None)
        };
        let rows = d.form().row(t.upmix.choice_label, chooser(d, view));
        let rows = if view.effective == UpmixerChoice::Plugin {
            rows.row_led(t.upmix.plugin_title, 21., plugin(d, view))
        } else {
            rows
        };
        d.panel(id, name.clone(), item)
            .lane(view.endpoint)
            .lead(purpose)
            .aside(aside)
            .children(under)
            .child(rows.draw())
            .draw()
    })
}

/// The three upmixers, each with what it does under its name.
fn chooser(d: &Draw, view: &EndpointUpmixView) -> Vec<AnyElement> {
    let t = d.t;
    let p = &d.p;
    let endpoint = view.endpoint;
    let sending =
        d.is_sending(|it| matches!(it, Intent::SetUpmixer(to) if to.endpoint == endpoint));
    let radios = choices(d.frame, view).map(|choice| {
        let key = format!(
            "upmixer-{endpoint}-{}",
            match choice.choice {
                UpmixerChoice::FirstParty => "first_party",
                UpmixerChoice::Plugin => "plugin",
                UpmixerChoice::Off => "off",
            }
        );
        let run = d.sender(Intent::SetUpmixer(UpmixerSetting {
            endpoint,
            choice: choice.choice,
        }));
        let blocked: Option<SharedString> = choice.blocked.map(Into::into);
        let reason = d
            .lock(blocked.clone())
            .or_else(|| choice.checked.then(|| t.profile.in_use.into()));
        d.command(
            key.clone(),
            format!("{}: {}", t.upmix.choice_label, choice.name),
            None,
            reason,
            run.clone(),
        );
        let off = blocked.is_some() || d.busy();
        let checked = choice.checked;
        let dim = blocked.is_some();
        let defaulted = view.choice.is_none() && choice.choice == view.effective;
        let ring = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .mt(px(3.))
            .size(px(16.))
            .rounded_full()
            .border(px(2.))
            .border_color(if checked { p.ink } else { p.control })
            .when(dim, |this| this.opacity(0.5))
            .children(checked.then(|| div().size(px(8.)).rounded_full().bg(p.ink)));
        Radio::new(SharedString::from(key))
            .checked(checked)
            .disabled(off)
            .accessibility_label(format!("{}. {}", choice.name, choice.body))
            .when_some(blocked, |this, why| this.aria_description(why))
            .on_change(move |_, _, window, cx| run(window, cx))
            .flex()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(INNER))
            .border(px(1.))
            .border_color(if checked { p.ink } else { p.line_strong })
            .when(checked, |this| {
                this.shadow(vec![
                    gpui_kit::BoxShadow::new(px(0.), px(0.), p.ink)
                        .spread_radius(px(1.))
                        .inset(),
                ])
            })
            .focus_visible(|style| style.shadow(p.ring()))
            .map(|this| {
                if off {
                    this.cursor_not_allowed()
                } else {
                    this.cursor_pointer().hover(|style| style.bg(p.raised))
                }
            })
            .child(ring)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .when(dim, |this| this.text_color(p.text_2))
                            .child(print(choice.name).quiet())
                            .children(choice.blocked.map(|why| d.tag(why)))
                            .children(defaulted.then(|| d.tag(t.upmix.default_note))),
                    )
                    .child(
                        div()
                            .caption()
                            .text_color(p.text_2)
                            .child(print(choice.body).quiet()),
                    ),
            )
            .when(sending && checked, |this| {
                this.child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_end()
                        .child(spinner(p.text_2, px(16.))),
                )
            })
    });
    let group = RadioGroup::new(SharedString::from(format!("upmixer-{endpoint}")))
        .aria_label(format!(
            "{} {}",
            endpoint_name(t, endpoint),
            t.upmix.choice_label
        ))
        .key_context(OWN_ARROWS)
        .flex()
        .flex_col()
        .gap(px(8.))
        .w_full()
        .max_w(px(MEASURE))
        .children(radios);
    vec![
        Some(group.into_any_element()),
        delay_hint(t, view).map(|words| d.hint(words).into_any_element()),
        sending.then(|| d.hint(t.profile.applying).into_any_element()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn plugin(d: &Draw, view: &EndpointUpmixView) -> Vec<AnyElement> {
    let t = d.t;
    let u = &t.upmix;
    let endpoint = view.endpoint;
    let mine = sending_for(d.sending.as_deref()) == Some(endpoint);
    let scanning = mine && d.is_sending(|it| matches!(it, Intent::ChoosePlugin(_)));
    let pick = |key: String, label: &'static str, folder| {
        d.pick(key, label, plugin_dialog(t, folder), move |path| {
            Intent::ChoosePlugin(PluginChoice { endpoint, path })
        })
        .draw()
    };
    let about = match &view.plugin {
        None => vec![
            print(u.no_plugin).into_any_element(),
            d.hint(supervisor::choose_plugin_first(t.language))
                .into_any_element(),
        ],
        Some(plugin) => {
            let facts = [
                Some((u.plugin_name, plugin.name.clone())),
                Some((u.plugin_vendor, plugin.vendor.clone())),
                Some((u.plugin_format, format_name(t, plugin.format).to_owned())),
                (!view.inputs.is_empty()).then(|| (u.plugin_inputs, view.inputs.join(" "))),
                Some((u.plugin_path, plugin.path.clone())),
            ];
            vec![
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .gap(px(4.))
                    .children(facts.into_iter().flatten().map(|(label, value)| {
                        div()
                            .flex()
                            .gap(px(16.))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(56.))
                                    .text_color(d.p.text_2)
                                    .child(print(label)),
                            )
                            .child(div().min_w_0().child(print(value)))
                    }))
                    .into_any_element(),
            ]
        }
    };
    let open = editor_open(view);
    let editor = view.plugin.as_ref().map(|_| {
        d.act(
            format!("plugin-editor-{endpoint}"),
            u.open_editor,
            Intent::OpenPluginEditor(endpoint),
        )
        .waiting(u.opening)
        .locked((!open).then_some(u.editor_hint))
        .draw()
    });
    let closed = editor.is_some() && !open;
    let buttons = [
        pick(format!("plugin-folder-{endpoint}"), u.pick_folder, true),
        pick(format!("plugin-file-{endpoint}"), u.pick_file, false),
    ]
    .into_iter()
    .chain(editor);
    about
        .into_iter()
        .chain([actions(buttons).into_any_element()])
        .chain(scanning.then(|| d.hint(u.scanning).into_any_element()))
        .chain(closed.then(|| d.hint(u.editor_hint).into_any_element()))
        .collect()
}
