//! The status face. Each input's channel hangs under its jack: its name, its
//! format on segment readouts and a printed tag, what is wrong with it by an
//! LED and a number, a bar graph of its loudest sound and its volume. The
//! sound map stands in the middle, the output on the right, and the numbers
//! that say whether the sound is healthy on readouts under the inputs. The
//! sentences the numbers point at are on the legend plate beside them.
//!
//! Off, it is the same face with its lights out: a box does not lose its
//! parts when it is switched off.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ContentMask, Pixels, Point, canvas, div, relative};
use screen_kit::px;
use screen_model::entrance::{app_mode, pickers_locked};
use ssr_types::app::Phase;

use crate::channel::{Channel, app_row, asio, channels, input};
use crate::controls::output_row;
use crate::frame::{Columns, PAGE_TOP};
use crate::map::sound_map;
use crate::materials::rings;
use crate::numbers::{details, numbers};
use crate::output::output;
use crate::parts::{FINE, Notes, flow_arrow, group, rule, say, say_centred};
use crate::scope::Scope;

/// The status page.
pub(crate) fn status(scope: &Scope, below: bool) -> AnyElement {
    let snapshot = &scope.snapshot;
    let t = scope.t;
    let engine = scope.engine.as_deref().filter(|_| scope.is_running());
    let columns = Columns::of(scope);
    let wide = scope.wide();
    let mut notes = Notes::default();
    let mut list: Vec<Channel> = (0..3)
        .map(|lane| input(scope, &mut notes, lane, engine))
        .collect();
    list.push(asio(scope, &mut notes, engine));

    // A small window that is off keeps what can be done near the top: the
    // dark meters make way.
    let brief = !wide && engine.is_none();
    if brief {
        for channel in &mut list {
            channel.meter = None;
        }
    }
    // The bar graphs take what height the window has over.
    let spare = scope.size.1 / scope.k - 800.;
    let tall = if wide {
        (136. + spare).clamp(136., 260.)
    } else {
        130.
    };
    let side = columns.map.min(if wide { 278. } else { 300. });
    let inputs = channels(scope, columns, list, tall);
    let middle: Rc<Cell<Option<Point<Pixels>>>> = Rc::default();
    let place = middle.clone();
    let map = div()
        .flex_none()
        .w(scope.px(columns.map))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div().relative().child(sound_map(scope, side, below)).child(
                canvas(
                    move |bounds, _, _| place.set(Some(bounds.origin)),
                    |_, (), _, _| {},
                )
                .absolute()
                .top(scope.px(side / 2.))
                .left(relative(0.5))
                .size(px(0.)),
            ),
        )
        .children(
            (scope.manual && engine.is_some())
                .then(|| say_centred(scope, FINE, t.pedal.map_test).pt(scope.px(6.))),
        );
    let out = output(scope, engine, brief)
        .flex_none()
        .w(scope.px(columns.out));

    // What opens under the map, its frame's padding taken off.
    let room = if wide {
        columns.flow + columns.map + columns.out
    } else {
        scope.width()
    } - 32.;
    let mut under: Vec<AnyElement> = Vec::new();
    if let Some(lane) = scope.held.picking
        && app_mode(snapshot)
        && pickers_locked(t, snapshot).is_none()
    {
        under.push(app_row(scope, lane, room).into_any_element());
    }
    if snapshot.phase == Phase::Ready && scope.view.outputs_open {
        under.push(
            group(scope, t.wizard.outputs_label)
                .child(output_row(scope, "status-output", room))
                .into_any_element(),
        );
    }
    under.extend(notes.plate(scope).map(IntoElement::into_any_element));
    if app_mode(snapshot) && scope.manual {
        under.push(
            group(scope, t.entrance.apps_title)
                .child(say(scope, FINE, t.entrance.closed_app))
                .into_any_element(),
        );
    }

    let palette = scope.palette;
    let k = scope.k;
    let field = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let Some(middle) = middle.get() else { return };
            let reach = if wide {
                (side * 0.54, 210., 520.)
            } else {
                (side * 0.54, 190., 380.)
            };
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                rings(
                    palette,
                    middle,
                    (reach.0 * k, reach.1 * k, reach.2 * k),
                    15. * k,
                    window,
                );
            });
        },
    )
    .absolute()
    .inset_0()
    // Up to the rail, past the page's own margin: the rings run on under it
    // instead of ending in the open.
    .top(-scope.px(PAGE_TOP));

    let arrow = |shown: bool| {
        div()
            .flex_none()
            .w(scope.px(columns.flow))
            .h(scope.px(side))
            .flex()
            .items_center()
            .justify_center()
            .when(shown, |it| it.child(flow_arrow(scope)))
    };
    let stack = |list: Vec<AnyElement>| {
        div()
            .flex()
            .flex_col()
            .min_w(px(0.))
            .gap(scope.px(20.))
            .children(list)
    };
    let body = if wide {
        let main = div()
            .flex()
            .items_stretch()
            .child(inputs)
            .child(arrow(true))
            .child(map)
            .child(arrow(true))
            .child(out);
        let foot = div()
            .flex()
            .items_start()
            .gap(scope.px(columns.flow))
            .child(numbers(scope, columns.inputs(), engine))
            .child(stack(under).flex_1().pt(scope.px(10.)));
        div()
            .child(main)
            .child(rule(scope).my(scope.px(8.)))
            .child(foot)
    } else {
        let main = div()
            .flex()
            .items_start()
            .gap(scope.px(columns.flow))
            .child(map)
            .child(out);
        div()
            .child(inputs)
            .child(main.pt(scope.px(18.)))
            .when(!under.is_empty(), |it| {
                it.child(stack(under).pt(scope.px(24.)))
            })
            .when(!brief, |it| {
                it.child(rule(scope).my(scope.px(13.)))
                    .child(numbers(scope, scope.width(), engine))
            })
    };
    div()
        .relative()
        .flex_grow_1()
        .flex_shrink_0()
        .child(field)
        .child(
            body.relative()
                .flex()
                .flex_col()
                .children(engine.map(|engine| details(scope, engine).mt(scope.px(28.)))),
        )
        .id("status")
        .test_support()
        .into_any_element()
}
