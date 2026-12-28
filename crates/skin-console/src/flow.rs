//! The processing flow as a map (law 2): from the inputs through decode and
//! upmix and the renderer to the output, each stop saying what it does now.
//! A line moves only while its input has sound.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, Pixels, Point, canvas, div, point};
use screen_kit::{design, print, px};
use screen_model::entrance::{CAPTURE_LANES, app_label, app_mode, capture_state_word, lane_view};
use screen_model::format::{
    codec_name, describe_format, describe_output_format, describe_output_mode,
};
use screen_model::health::listening;
use screen_model::power::{ASIO_LANE, LANES};
use screen_model::upmix::{choice_name, upmix_state};
use ssr_types::SourceFormat;
use ssr_types::app::UpmixerChoice;
use ssr_types::status::EngineStatus;

use crate::controls::Type;
use crate::draw::Draw;
use crate::glyph::{fill, lane_mark, phase, started, stroke};
use crate::status::{lane_title, lanes, output_way};
use crate::theme::{INNER, Palette};

/// An input's box and the space between two; the lines are drawn to them.
const NODE: f32 = 60.;
const SPACE: f32 = 8.;
/// Between two stops.
const LINK: f32 = 36.;
/// Between the inputs and the stops under them in a narrow window.
const DROP: f32 = 32.;
/// The corners of the lines.
const BEND: f32 = 8.;

/// One input's stop.
struct Input {
    lane: u16,
    name: String,
    line: String,
    /// It has no app to take sound from.
    empty: bool,
    sounds: bool,
}

/// An input has sound now: a sound in the scene is its, or a DAW plays.
fn sounds(engine: &EngineStatus, lane: u16) -> bool {
    if usize::from(lane) == ASIO_LANE {
        return engine.asio.as_ref().is_some_and(|asio| {
            asio.fault_reason.is_none() && asio.client_pid != 0 && !asio.clock_fault
        });
    }
    engine
        .scene
        .iter()
        .any(|object| u16::from(object.lane) == lane)
}

fn inputs(d: &Draw, engine: Option<&EngineStatus>) -> Vec<Input> {
    let t = d.t;
    let snapshot = &d.snapshot;
    let apps = app_mode(snapshot);
    lanes(snapshot)
        .into_iter()
        .map(|lane| {
            let asio = usize::from(lane) == ASIO_LANE;
            // With the apps' sound a lane names its app and how that is.
            let app = lane_view(snapshot, lane).filter(|_| apps);
            let line = match (engine, asio) {
                (_, false) if apps => app.map_or_else(
                    || t.profile.none.to_owned(),
                    |app| {
                        format!(
                            "{} · {}",
                            app_label(&app.exe, &app.display_name),
                            capture_state_word(t, app.state)
                        )
                    },
                ),
                (None, _) => t.status.engine_off.to_owned(),
                (Some(engine), false) => {
                    describe_format(t, engine.endpoints[usize::from(lane)].format)
                }
                (Some(engine), true) => match &engine.asio {
                    None => t.console.waiting.to_owned(),
                    Some(asio) if asio.fault_reason.is_some() => t.status.asio_failed.to_owned(),
                    Some(asio) if asio.client_exe.is_empty() => "-".to_owned(),
                    Some(asio) => asio.client_exe.clone(),
                },
            };
            let empty = apps && !asio && app.is_none();
            Input {
                lane,
                name: lane_title(d, lane),
                line,
                empty,
                sounds: !empty && engine.is_some_and(|engine| sounds(engine, lane)),
            }
        })
        .collect()
}

/// The formats that come in now, each once.
fn formats(d: &Draw, engine: Option<&EngineStatus>, inputs: &[Input]) -> String {
    let t = d.t;
    let Some(engine) = engine else {
        return t.status.engine_off.to_owned();
    };
    let mut names: Vec<String> = Vec::new();
    for input in inputs.iter().filter(|input| !input.empty) {
        let lane = usize::from(input.lane);
        let name = match engine.endpoints.get(lane).filter(|_| lane < LANES) {
            Some(endpoint) => match endpoint.format {
                Some(SourceFormat::Pcm(pcm)) if pcm.channel_mask == 0 => t.format.direct.to_owned(),
                Some(SourceFormat::Pcm(_)) => t.format.pcm.to_owned(),
                Some(SourceFormat::Bitstream(stream)) => codec_name(t, stream.codec),
                None => continue,
            },
            None => continue,
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        t.status.no_input.to_owned()
    } else {
        names.join(", ")
    }
}

pub(crate) fn panel(d: &Draw, item: usize, cx: &mut App) -> AnyElement {
    let t = d.t;
    let c = &t.console;
    let p = &d.p;
    let snapshot = &d.snapshot;
    let apps = app_mode(snapshot);
    let engine = d.engine.as_deref().filter(|_| d.is_running());
    let inputs = inputs(d, engine);
    let any = inputs.iter().any(|input| input.sounds);
    // The meters redraw the page thirty times a second while anything can
    // sound; the dashes go on from the time, so no frame is asked for here.
    let moved = if cx.reduce_motion() {
        None
    } else {
        let now = cx.background_executor().now();
        let since = now.duration_since(started(cx));
        Some(phase(since, std::time::Duration::from_millis(900)))
    };

    let upmixers: Vec<Div> = snapshot
        .upmix
        .endpoints
        .iter()
        .filter(|view| {
            view.effective != UpmixerChoice::Off
                && usize::from(view.endpoint) < LANES
                && (!apps || CAPTURE_LANES.contains(&view.endpoint))
        })
        .map(|view| {
            let state = upmix_state(t, snapshot, view, false);
            div()
                .flex()
                .gap(px(6.))
                .child(
                    div()
                        .flex_none()
                        .pt(px(4.5))
                        .child(lane_mark(p, view.endpoint, px(12.))),
                )
                .child(div().min_w_0().child(print(format!(
                    "{} · {}",
                    choice_name(t, view.effective),
                    state.label
                ))))
        })
        .collect();
    let directions = engine.map_or(snapshot.profile.directions.len(), |engine| {
        engine.directions.len()
    });
    let decode = stop(d, c.decode)
        .child(print(formats(d, engine, &inputs)))
        .map(|this| {
            if upmixers.is_empty() {
                this.child(d.muted(t.upmix.off))
            } else {
                this.children(upmixers)
            }
        });
    let render = stop(d, c.render)
        .child(print(listening(t, snapshot)))
        .child(d.muted((c.directions)(&directions)));
    let device = snapshot
        .chosen_output
        .as_ref()
        .map_or(t.status.no_output, |output| output.name.as_str());
    let output = stop(d, t.status.output)
        .child(print(device.to_owned()))
        .map(|this| match engine {
            None => this.child(d.muted(output_way(d))),
            Some(engine) => this
                .child(d.muted(describe_output_mode(t, engine)))
                .child(d.muted(describe_output_format(t, engine)).figures()),
        });

    let caption = if apps {
        t.entrance.app_sound
    } else {
        t.status.entrances
    };
    let wide = d.room.width >= 760.;
    let link = |any| {
        across(p, any, moved)
            .self_center()
            .flex_none()
            .w(px(if wide { LINK } else { 24. }))
    };
    let share = |stop: Div, share: f32| stop.flex_basis(px(0.)).flex_grow(share);
    let flow = if wide {
        let boxes = div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(SPACE))
            .children(inputs.iter().map(|input| input_stop(d, input, None)));
        div()
            .flex()
            .items_center()
            .child(share(boxes, 1.6))
            .child(gather(p, &inputs, moved))
            .child(share(decode, 1.05))
            .child(link(any))
            .child(share(render, 1.))
            .child(link(any))
            .child(share(output, 1.2))
    } else {
        // The inputs over the three stops, each with its own mark of sound.
        // An odd last one takes its row, so a line comes out of both columns.
        let pairs = inputs.chunks(2).map(|pair| {
            div().flex().gap(px(SPACE)).children(
                pair.iter()
                    .map(|input| share(input_stop(d, input, Some(moved)), 1.)),
            )
        });
        div()
            .flex()
            .flex_col()
            .child(div().flex().flex_col().gap(px(SPACE)).children(pairs))
            .child(gather_down(p, any, moved).h(px(DROP)))
            .child(
                div()
                    .flex()
                    .child(share(decode, 1.))
                    .child(link(any))
                    .child(share(render, 1.))
                    .child(link(any))
                    .child(share(output, 1.1)),
            )
    };
    d.panel("flow", c.flow_title, item)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(d.hint(caption))
                .child(flow),
        )
        .draw()
}

fn stop(d: &Draw, title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(2.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(INNER))
        .border(px(1.))
        .border_color(d.p.line_strong)
        .child(div().caption().text_color(d.p.text_2).child(print(title)))
}

/// `mark` draws its own line of sound inside the box, where none leaves it.
fn input_stop(d: &Draw, input: &Input, mark: Option<Option<f32>>) -> Div {
    let p = &d.p;
    let ink = p.lane(input.lane);
    div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(8.))
        .h(px(NODE))
        .px(px(12.))
        .rounded(px(INNER))
        .border(px(1.))
        .border_color(p.line_strong)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(lane_mark(p, input.lane, px(12.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(print(input.name.clone()).one_line()),
                        ),
                )
                .child(
                    div()
                        .caption()
                        .text_color(p.text_2)
                        .child(print(input.line.clone()).one_line()),
                ),
        )
        .children(mark.filter(|_| input.sounds).map(|moved| {
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    let y = bounds.center().y;
                    let ends = [point(bounds.left(), y), point(bounds.right(), y)];
                    sound(&ends, moved, ink, window);
                },
            )
            .flex_none()
            .w(px(20.))
            .h(px(8.))
        }))
}

/// The dashes of a line with sound, `moved` of a dash along; whole where
/// nothing is to move.
fn sound(line: &[Point<Pixels>], moved: Option<f32>, ink: Hsla, window: &mut gpui_kit::Window) {
    const ON: f32 = 6.;
    const OFF: f32 = 4.;
    let Some(moved) = moved else {
        stroke(line, false, 2., None, ink, window);
        return;
    };
    let mut at = moved * (ON + OFF) - OFF - ON;
    let mut dash = Vec::new();
    let mut walked = 0.;
    for pair in line.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let length = design(to.x - from.x).hypot(design(to.y - from.y));
        if length <= 0. {
            continue;
        }
        let on = |s: f32| from + (to - from) * ((s - walked) / length).clamp(0., 1.);
        loop {
            let (start, end) = (at, at + ON);
            if start >= walked + length {
                break;
            }
            if end > walked {
                if dash.is_empty() || start > walked {
                    dash = vec![on(start.max(walked))];
                }
                if end > walked + length {
                    // It goes on round the corner.
                    dash.push(to);
                    break;
                }
                dash.push(on(end));
                stroke(&dash, false, 2., None, ink, window);
                dash.clear();
            }
            at += ON + OFF;
        }
        walked += length;
    }
    if dash.len() > 1 {
        stroke(&dash, false, 2., None, ink, window);
    }
}

fn idle(line: &[Point<Pixels>], ink: Hsla, window: &mut gpui_kit::Window) {
    stroke(line, false, 1.5, Some(&[3., 4.]), ink, window);
}

/// Where a line arrives.
fn head(tip: Point<Pixels>, along: Point<f32>, ink: Hsla, window: &mut gpui_kit::Window) {
    let at = |back: f32, side: f32| {
        tip + point(
            px(-along.x * back - along.y * side),
            px(-along.y * back + along.x * side),
        )
    };
    fill(&[tip, at(6., 4.), at(6., -4.)], ink, window);
}

/// From one stop to the next.
fn across(p: &Palette, any: bool, moved: Option<f32>) -> gpui_kit::Canvas<()> {
    let (still, live) = (p.line_strong, p.text_2);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let y = bounds.center().y;
            let line = [
                point(bounds.left() + px(4.), y),
                point(bounds.right() - px(9.), y),
            ];
            let ink = if any { live } else { still };
            if any {
                sound(&line, moved, ink, window);
            } else {
                idle(&line, ink, window);
            }
            head(
                point(bounds.right() - px(3.), y),
                point(1., 0.),
                ink,
                window,
            );
        },
    )
    .h(px(12.))
}

/// From the two columns of inputs down to the first stop of the row under
/// them: out of the middle of each column to a line that all share.
fn gather_down(p: &Palette, any: bool, moved: Option<f32>) -> gpui_kit::Canvas<()> {
    let (still, live) = (p.line_strong, p.text_2);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            // Over the middle of the first of the three stops.
            let x = bounds.left() + bounds.size.width / 6.;
            let (top, foot) = (bounds.top() + px(3.), bounds.bottom() - px(9.));
            let shared = bounds.top() + px(3. + BEND);
            let column = |at: f32| bounds.left() + bounds.size.width * at;
            let (near, far) = (column(0.25), column(0.75));
            let mut line = vec![point(far, top)];
            turn(&mut line, point(far, shared), point(-1., 0.));
            turn(&mut line, point(x, shared), point(0., 1.));
            line.push(point(x, foot));
            let mut joins = vec![point(near, top)];
            turn(&mut joins, point(near, shared), point(-1., 0.));
            let ink = if any { live } else { still };
            if any {
                stroke(&joins, false, 2., None, ink, window);
                sound(&line, moved, ink, window);
            } else {
                idle(&joins, ink, window);
                idle(&line, ink, window);
            }
            head(
                point(x, bounds.bottom() - px(3.)),
                point(0., 1.),
                ink,
                window,
            );
        },
    )
    .w_full()
}

/// Takes `line` round `corner`, on its way there now, to leave it `along`.
fn turn(line: &mut Vec<Point<Pixels>>, corner: Point<Pixels>, along: Point<f32>) {
    let Some(from) = line.last().copied() else {
        return;
    };
    let way = corner - from;
    let long = design(way.x).hypot(design(way.y)).max(f32::EPSILON);
    let before = point(design(way.x) / long, design(way.y) / long);
    let bend = BEND.min(long);
    for step in 0..=6 {
        let (sin, cos) = (std::f32::consts::FRAC_PI_2 * step as f32 / 6.).sin_cos();
        let (back, on) = (bend * (1. - sin), bend * (1. - cos));
        line.push(
            corner
                + point(
                    px(along.x * on - before.x * back),
                    px(along.y * on - before.y * back),
                ),
        );
    }
}

/// From every input to the first stop: each its own way to a common trunk.
fn gather(p: &Palette, inputs: &[Input], moved: Option<f32>) -> impl IntoElement {
    let height = inputs.len() as f32 * (NODE + SPACE) - SPACE;
    let ways: Vec<(Hsla, bool)> = inputs
        .iter()
        .map(|input| (p.lane(input.lane), input.sounds))
        .collect();
    let (still, live) = (p.line_strong, p.text_2);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let trunk = bounds.left() + px(LINK * 0.5);
            let middle = bounds.center().y;
            let row = |at: usize| bounds.top() + px(at as f32 * (NODE + SPACE) + NODE * 0.5);
            // The input's own part, round the corner to the trunk, and the
            // way along the trunk that all share.
            let own = |at: usize| {
                let y = row(at);
                let mut line = vec![point(bounds.left() + px(4.), y)];
                let gap = design(middle - y);
                if gap.abs() < 1. {
                    line.push(point(trunk, y));
                    return line;
                }
                let bend = BEND.min(gap.abs()) * gap.signum();
                line.push(point(trunk - px(bend.abs()), y));
                for step in 1..=6 {
                    let turn = std::f32::consts::FRAC_PI_2 * step as f32 / 6.;
                    line.push(point(
                        trunk - px(bend.abs() * (1. - turn.sin())),
                        y + px(bend * (1. - turn.cos())),
                    ));
                }
                line
            };
            let shared = |at: usize| {
                let y = row(at);
                let gap = design(middle - y);
                let bend = BEND.min(gap.abs()) * gap.signum();
                [point(trunk, y + px(bend)), point(trunk, middle)]
            };
            for (at, (_, on)) in ways.iter().enumerate() {
                if !on {
                    idle(&own(at), still, window);
                    idle(&shared(at), still, window);
                }
            }
            let any = ways.iter().any(|(_, on)| *on);
            for (at, (_, on)) in ways.iter().enumerate() {
                if *on {
                    stroke(&shared(at), false, 2., None, live, window);
                }
            }
            for (at, (ink, on)) in ways.iter().enumerate() {
                if *on {
                    sound(&own(at), moved, *ink, window);
                }
            }
            let last = [point(trunk, middle), point(bounds.right() - px(9.), middle)];
            let ink = if any { live } else { still };
            if any {
                sound(&last, moved, ink, window);
            } else {
                idle(&last, ink, window);
            }
            head(
                point(bounds.right() - px(3.), middle),
                point(1., 0.),
                ink,
                window,
            );
        },
    )
    .flex_none()
    .w(px(LINK))
    .h(px(height))
}
