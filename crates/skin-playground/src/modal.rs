//! The five dialogs: three that ask for a favour after a feature was used
//! (법칙 3), and two that hold on to who is leaving (법칙 10).
//!
//! None of them stands in the way: what was done is done before they open,
//! Escape, the cross and the page behind close them, and the way out is two
//! presses however often it is asked.

use std::time::Duration;

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Dialog, DialogChangeReason};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Div, Entity, FocusHandle, FontWeight, Role,
    SharedString, Window, div, ease_out_quint,
};
use screen_kit::{Frame, Link, print, px, viewport};
use screen_model::SkinQuestion;
use ssr_i18n::screen::Own;
use ssr_types::app::Skin;

use crate::button::{Look, bare, button};
use crate::emoji;
use crate::hype::{Asking, Favour, Hype, Mood};
use crate::paint::{Flying, aurora, cross, star};
use crate::theme::Brand;

const WIDTH: f32 = 440.;
const CORNER: f32 = 20.;
/// Lower than this, a dialog's head gives its height to the words.
pub(crate) const LOW: f32 = 640.;
const OPENS: Duration = Duration::from_millis(220);

/// What a dialog says, before it is laid out.
struct Sheet {
    /// The dialog's handle.
    id: &'static str,
    flying: Flying,
    sign: &'static str,
    title: SharedString,
    words: Vec<AnyElement>,
    /// Stay in sight however low the window is.
    actions: AnyElement,
}

struct Desk<'a> {
    b: &'a Brand,
    own: &'static Own,
    frame: &'a Frame,
    hype: &'a Entity<Hype>,
    first: FocusHandle,
}

/// The dialog that is open, if one is.
pub(crate) fn dialog(
    b: &Brand,
    own: &'static Own,
    frame: &Frame,
    hype: &Entity<Hype>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (asking, first, focus) = {
        let hype = hype.read(cx);
        (hype.asking, hype.first.clone(), hype.dialog.clone())
    };
    let desk = Desk {
        b,
        own,
        frame,
        hype,
        first,
    };
    let sheet = match (frame.view.skin_question, asking) {
        (Some(SkinQuestion::Leave { to }), _) => desk.stay(to),
        (Some(SkinQuestion::LeaveAgain { .. }), _) => desk.offer(),
        // Into the playground: the warning is over the other skin.
        (Some(SkinQuestion::Enter), _) | (None, None) => return None,
        (None, Some(asking)) => desk.favour(asking, window, cx),
    };
    Some(desk.lay(sheet, focus, window, cx))
}

fn words(b: &Brand, text: impl AsRef<str>) -> AnyElement {
    div()
        .text_color(b.p.text_2)
        .child(print(emoji::hold(text.as_ref())))
        .into_any_element()
}

impl Desk<'_> {
    /// Closes whichever dialog is open, as its no.
    fn close(&self) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
        let hype = self.hype.clone();
        let screen = self.frame.screen.clone();
        let leaving = self.frame.view.skin_question.is_some();
        move |window, cx| {
            if leaving {
                screen.update(cx, |screen, cx| screen.answer(false, cx));
            } else {
                hype.update(cx, |hype, cx| hype.close(window, cx));
            }
        }
    }

    /// Closes the favour, goes to one of the two pages there are, and thanks.
    fn answer(
        &self,
        link: Option<Link>,
        title: impl Into<SharedString>,
        body: &'static str,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let (hype, screen) = (self.hype.clone(), self.frame.screen.clone());
        let title = title.into();
        // Going to one of them is worth a party, a no is not.
        let mood = link.map_or(Mood::Sober, |_| Mood::Festive);
        move |window, cx| {
            hype.update(cx, |hype, cx| {
                hype.close(window, cx);
                hype.toast(title.clone(), body, mood, cx);
            });
            if let Some(link) = link {
                screen.update(cx, |screen, cx| screen.open_link(link, cx));
            }
        }
    }

    fn favour(&self, asking: Asking, window: &Window, cx: &App) -> Sheet {
        let feature = (asking.feature.name)(&self.own.features);
        match asking.favour {
            Favour::Alms => self.alms(feature),
            Favour::Star => self.starring(feature),
            Favour::Rating => self.rating(feature, window, cx),
        }
    }

    fn alms(&self, feature: &'static str) -> Sheet {
        let (b, m, t) = (self.b, &self.own.modal, &self.own.toast);
        Sheet {
            id: "playground-beg",
            flying: Flying::Sparkles,
            sign: "🥺",
            title: m.beg_title.into(),
            words: vec![words(b, (m.beg_lead)(&feature)), words(b, m.beg_story)],
            actions: div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(pair(
                    button(
                        b,
                        "playground-give",
                        m.give,
                        Look::Loud,
                        self.answer(Some(Link::Sponsors), t.give_title, t.give_body),
                    )
                    .track_focus(&self.first),
                    button(
                        b,
                        "playground-starve",
                        m.starve,
                        Look::Plain,
                        self.starve(feature),
                    ),
                ))
                .child(
                    div()
                        .text_center()
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(b.p.text_2)
                        .child(print((m.beg_foot)(&feature)).balance()),
                )
                .into_any_element(),
        }
    }

    fn starve(&self, feature: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
        let t = &self.own.toast;
        let hype = self.hype.clone();
        move |window, cx| {
            hype.update(cx, |hype, cx| {
                hype.close(window, cx);
                hype.toast(t.starve_title, (t.starve_body)(&feature), Mood::Sober, cx);
            });
        }
    }

    fn starring(&self, feature: &'static str) -> Sheet {
        let (b, m, t) = (self.b, &self.own.modal, &self.own.toast);
        Sheet {
            id: "playground-yesno",
            flying: Flying::Stars,
            sign: "⭐",
            title: (m.yesno_title)(&feature).into(),
            words: vec![words(b, m.yesno_body)],
            actions: pair(
                button(
                    b,
                    "playground-yes",
                    m.yes,
                    Look::Loud,
                    self.answer(Some(Link::Repo), t.yes_title, t.yes_body),
                )
                .track_focus(&self.first),
                button(
                    b,
                    "playground-no",
                    m.no,
                    Look::Plain,
                    self.answer(None, t.no_title, t.no_body),
                ),
            )
            .into_any_element(),
        }
    }

    /// Five stars to press. The rating goes nowhere; the repository opens.
    fn rating(&self, feature: &'static str, window: &Window, cx: &App) -> Sheet {
        let (b, m) = (self.b, &self.own.modal);
        let hype = self.hype.read(cx);
        let focused = window
            .last_input_was_keyboard()
            .then(|| hype.stars.iter().position(|star| star.is_focused(window)))
            .flatten();
        let lit = hype.lit.or(focused);
        let stars = hype.stars.iter().enumerate().map(|(at, focus)| {
            self.star(at, lit.is_some_and(|lit| at <= lit))
                .track_focus(focus)
        });
        let light = self.hype.clone();
        let row = div()
            .id("playground-rating")
            .role(Role::Group)
            .aria_label(m.stars_label)
            .flex()
            .justify_center()
            .gap(px(4.))
            .on_hover(move |over, _, cx| {
                if !over {
                    light.update(cx, |hype, cx| hype.light(None, cx));
                }
            })
            .children(stars);
        let grade = |at: usize| m.grades.get(at).copied().unwrap_or_default();
        let last = m.grades.len() - 1;
        // Under the row: its two ends, or what the lit stars say. Inset as
        // the first and the last star are in their buttons.
        let caption = div()
            .w(px(276.))
            .px(px(10.))
            .flex()
            .justify_between()
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(b.p.text_2)
            .map(|this| match lit {
                Some(at) => this
                    .justify_center()
                    .font_weight(FontWeight::BOLD)
                    .text_color(b.p.text)
                    .child(print(grade(at)).quiet()),
                None => this
                    .child(print(grade(0)).quiet())
                    .child(print(grade(last)).quiet()),
            });
        Sheet {
            id: "playground-stars",
            flying: Flying::Stars,
            sign: "🌟",
            title: (m.stars_title)(&feature).into(),
            words: vec![
                words(b, m.stars_body),
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .pt(px(4.))
                    .child(row)
                    .child(caption)
                    .into_any_element(),
            ],
            actions: button(b, "playground-later", m.later, Look::Faint, self.close())
                .track_focus(&self.first)
                .into_any_element(),
        }
    }

    fn star(&self, at: usize, lit: bool) -> gpui_kit::base::Button {
        const IDS: [&str; 5] = [
            "playground-star-1",
            "playground-star-2",
            "playground-star-3",
            "playground-star-4",
            "playground-star-5",
        ];
        let (b, m, t) = (self.b, &self.own.modal, &self.own.toast);
        let count = at + 1;
        let grade = m.grades.get(at).copied().unwrap_or_default();
        let light = self.hype.clone();
        let rate = self.answer(Some(Link::Repo), (t.rated_title)(&count), t.rated_body);
        bare(IDS[at], (m.star)(&count, &grade), rate)
            .size(px(52.))
            .rounded(px(12.))
            .hover(|style| style.bg(b.p.raised))
            .active(|style| style.bg(b.p.line))
            .focus_visible(|style| style.shadow(b.ring()))
            .on_mouse_move(move |_, _, cx| {
                light.update(cx, |hype, cx| hype.light(Some(at), cx));
            })
            .child(star(b, lit, px(36.)))
    }

    /// First the benefits that would be lost.
    fn stay(&self, to: Skin) -> Sheet {
        let (b, s) = (self.b, &self.own.stay);
        let names = &self.frame.t.skins;
        let name = match to {
            Skin::Standard => names.standard,
            Skin::Pedal => names.pedal,
            Skin::Console => names.console,
            Skin::Playground => names.playground,
        };
        let p = &b.p;
        let losses = div()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .border(px(1.))
            .border_color(p.line)
            .bg(p.raised)
            .font_weight(FontWeight::BOLD)
            .children(s.losses.iter().enumerate().map(|(at, loss)| {
                let (sign, loss) = emoji::split(loss);
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(12.))
                    .py(px(8.))
                    .when(at > 0, |this| this.border_t(px(1.)).border_color(p.line))
                    .children(sign.map(|sign| {
                        div()
                            .flex_none()
                            .w(px(22.))
                            .text_size(px(16.))
                            .child(print(sign.to_owned()).quiet())
                    }))
                    .child(div().min_w_0().child(print(loss.to_owned())))
            }));
        Sheet {
            id: "playground-stay",
            flying: Flying::Sparkles,
            sign: "😭",
            title: s.title.into(),
            words: vec![words(b, (s.lead)(&name)), losses.into_any_element()],
            actions: self.hold(s.stay, s.leave),
        }
    }

    /// Then the discount.
    fn offer(&self) -> Sheet {
        let s = &self.own.stay;
        Sheet {
            id: "playground-offer",
            flying: Flying::Confetti,
            sign: "🎁",
            title: s.offer_title.into(),
            words: vec![words(self.b, s.offer_body)],
            actions: self.hold(s.offer_stay, s.offer_leave),
        }
    }

    /// The bright way to stay, and under it the small grey one out.
    fn hold(&self, stay: &'static str, leave: &'static str) -> AnyElement {
        let screen = self.frame.screen.clone();
        let onward = move |_: &mut Window, cx: &mut App| {
            screen.update(cx, |screen, cx| screen.answer(true, cx));
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                button(self.b, "playground-remain", stay, Look::Loud, self.close())
                    .track_focus(&self.first),
            )
            .child(div().flex().justify_center().child(button(
                self.b,
                "playground-leave",
                leave,
                Look::Faint,
                onward,
            )))
            .into_any_element()
    }

    fn lay(&self, sheet: Sheet, focus: FocusHandle, window: &Window, cx: &mut App) -> AnyElement {
        let b = self.b;
        let p = &b.p;
        let view = viewport(window);
        let low = view.height < LOW;
        let (head, tile, sign) = if low {
            (56., 48., 26.)
        } else {
            (104., 68., 38.)
        };
        let close = self.close();
        let dismiss = close.clone();
        let id = sheet.id;
        let title = sheet.title.clone();
        let popup = div()
            .id(id)
            .test_support()
            .relative()
            .occlude()
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .max_h(px(view.height - 32.))
            .rounded(px(CORNER))
            .bg(p.surface)
            .shadow(b.float.clone())
            .text_size(px(14.))
            .line_height(px(22.))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h(px(head + tile / 2.))
                    .child(aurora(b, sheet.flying, WIDTH, head, CORNER))
                    .child(
                        div()
                            .absolute()
                            .left(px(24.))
                            .bottom_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(tile))
                            .rounded(px(tile * 0.28))
                            .border(px(1.))
                            .border_color(p.line)
                            .bg(p.surface)
                            .shadow(p.lift.clone())
                            .text_size(px(sign))
                            .line_height(px(sign * 1.2))
                            .child(print(sheet.sign).quiet()),
                    )
                    .child(self.cross(close)),
            )
            .child(
                div()
                    .id("playground-words")
                    .flex()
                    .flex_col()
                    .flex_shrink(1.)
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(if low { 8. } else { 12. }))
                    .px(px(24.))
                    .pt(px(12.))
                    .pb(px(4.))
                    .child(
                        div()
                            .id("playground-title")
                            .role(Role::Heading)
                            .aria_level(2)
                            .aria_label(title.clone())
                            .text_size(px(20.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .child(print(title.clone()).balance().quiet()),
                    )
                    .children(sheet.words),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(24.))
                    .pt(px(if low { 10. } else { 16. }))
                    .pb(px(if low { 14. } else { 20. }))
                    .child(sheet.actions),
            )
            .with_animation(
                id,
                Animation::new(OPENS).with_easing(ease_out_quint()),
                |this, at| this.opacity(at).top(px(12. * (1. - at))),
            );
        Dialog::new(cx)
            // Over the command palette, should one be open.
            .layer(1, true)
            .focus_handle(focus)
            .accessibility_label(title)
            .backdrop(div().size_full().bg(p.scrim))
            .popup(popup)
            .on_open_change(move |open, reason, window, cx| {
                // Enter belongs to the button that has the keyboard.
                if !open && reason != DialogChangeReason::Confirm {
                    dismiss(window, cx);
                }
            })
            .into_any_element()
    }

    /// On the dark glass that every picture's close button is on.
    fn cross(&self, close: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement {
        let white = self.b.on;
        div().absolute().top(px(12.)).right(px(12.)).child(
            bare("playground-close", self.own.modal.close, close)
                .size(px(32.))
                .rounded_full()
                .bg(gpui_kit::black().opacity(0.28))
                .hover(|style| style.bg(gpui_kit::black().opacity(0.42)))
                .active(|style| style.bg(gpui_kit::black().opacity(0.55)))
                .focus_visible(|style| style.border(px(2.)).border_color(white))
                .child(cross(white)),
        )
    }
}

/// Two buttons of one width.
fn pair(yes: impl IntoElement, no: impl IntoElement) -> Div {
    let half = || {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
    };
    div()
        .flex()
        .gap(px(10.))
        .child(half().child(yes))
        .child(half().child(no))
}
