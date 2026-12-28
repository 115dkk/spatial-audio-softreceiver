//! The status face's inputs: a channel hangs under each jack.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, ElementId, SharedString, Stateful, div};
use screen_kit::px;
use screen_model::Tone as Meaning;
use screen_model::entrance::{
    PASS_LANE, app_mode, capture_state_word, choose_app, lane_name, lane_view, picker_key,
    picker_options, pickers_locked,
};
use screen_model::format::{
    chain_error_total, codec_name, count, describe_carrier, describe_format, describe_samples,
    describe_unsupported, describe_volume, rate_khz, signed,
};
use screen_model::status::{asio_line, endpoint_name, upmix_line};
use ssr_types::SourceFormat;
use ssr_types::app::{CaptureState, Intent};
use ssr_types::status::{EndpointStatus, EngineStatus};

use crate::frame::{ASIO, Columns};
use crate::parts::{
    Cap as _, Glow, IKey, KeyRow, LABEL, Notes, SMALL, Stop, Type, VALUE, group, ladder, lock_lamp,
    mark, readout, say, tag,
};
use crate::scope::Scope;
use crate::theme::Tone;

/// The parts of one input's channel, a row of the face each, so every
/// input's bar graph starts and ends on the same line.
pub(crate) struct Channel {
    pub lane: u16,
    name: SharedString,
    format: Div,
    key: Option<AnyElement>,
    marks: Vec<Div>,
    pub meter: Option<Div>,
}

pub(crate) fn lamp_name(scope: &Scope, lane: u16) -> SharedString {
    scope
        .t
        .pedal
        .lamps
        .get(usize::from(lane))
        .map_or_else(|| lane.to_string().into(), |it| (*it).into())
}

const VALUE_IN: Type = VALUE.leading(1.35);

/// An input's format as parts (법칙 1): its channel count and its rate on
/// readouts, what it is on a printed tag, a bitstream's carrier under them,
/// and the whole sentence for a screen reader. Dark while the engine is off.
fn format_parts(scope: &Scope, status: Option<&EndpointStatus>, under: Div) -> Div {
    let t = scope.t;
    let (channels, rate) = match status.map(|it| it.format) {
        None => (String::new(), String::new()),
        Some(None) => ("-".to_owned(), "-".to_owned()),
        Some(Some(SourceFormat::Pcm(pcm))) => (pcm.channels.to_string(), rate_khz(pcm.sample_rate)),
        Some(Some(SourceFormat::Bitstream(stream))) => {
            let known = |there: bool, words: String| if there { words } else { "-".to_owned() };
            (
                known(
                    stream.encoded_channels > 0,
                    stream.encoded_channels.to_string(),
                ),
                known(stream.encoded_rate > 0, rate_khz(stream.encoded_rate)),
            )
        }
    };
    let said = status.map_or_else(String::new, |it| describe_format(t, it.format));
    let line = |cells: usize, value: &str, unit: &'static str| {
        readout(scope, (cells, 16.), value, unit, "")
    };
    div()
        .relative()
        .flex()
        .flex_col()
        .items_start()
        .gap(scope.px(8.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x(scope.px(12.))
                .gap_y(scope.px(5.))
                .child(line(2, &channels, t.pedal.channels_unit))
                .child(line(3, &rate, "kHz")),
        )
        .child(under)
        .children((!said.is_empty()).then(|| scope.spoken(said)))
}

/// What the format is, on a tag, and a bitstream's carrier.
fn format_words(scope: &Scope, status: &EndpointStatus) -> Div {
    let t = scope.t;
    let (kind, samples): (SharedString, Option<SharedString>) = match status.format {
        None => (t.status.no_input.into(), None),
        Some(SourceFormat::Pcm(pcm)) => {
            let kind = if pcm.channel_mask == 0 {
                t.format.direct
            } else {
                t.format.pcm
            };
            (kind.into(), Some(describe_samples(&pcm).into()))
        }
        Some(SourceFormat::Bitstream(stream)) => (codec_name(t, stream.codec).into(), None),
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(scope.px(4.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(scope.px(3.))
                .child(tag(scope, kind))
                .children(samples.map(|it| tag(scope, it))),
        )
        .children(describe_carrier(t, status.format).map(|it| say(scope, SMALL, it)))
}

/// The bar graph and the volume beside its foot.
fn meter(scope: &Scope, lane: u16, status: Option<&EndpointStatus>) -> Div {
    let t = scope.t;
    let volume = (lane != ASIO).then(|| {
        let (value, said) = match status {
            Some(status) => (
                signed(status.volume_db),
                describe_volume(t, status.volume_db, status.muted),
            ),
            None => (String::new(), String::new()),
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .items_start()
            .justify_end()
            .gap(scope.px(6.))
            .children(
                status
                    .is_some_and(|it| it.muted)
                    .then(|| tag(scope, t.status.muted)),
            )
            .child(readout(scope, (4, 18.), &value, "dB", said))
    });
    div()
        .flex()
        .h_full()
        .gap(scope.px(11.))
        .child(ladder(scope, lane, status.is_some() || lane == ASIO))
        .children(volume)
}

/// An input the driver or an app plays into.
pub(crate) fn input(
    scope: &Scope,
    notes: &mut Notes,
    lane: u16,
    engine: Option<&EngineStatus>,
) -> Channel {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let apps = app_mode(snapshot);
    let source = lamp_name(scope, lane);
    let closed = apps && (lane == PASS_LANE || lane_view(snapshot, lane).is_none());
    let status = engine
        .filter(|_| !closed)
        .and_then(|it| it.endpoints.get(usize::from(lane)));
    let mut marks = Vec::new();
    let mut note = |notes: &mut Notes, tone: Tone, glow: Glow, words: String| {
        let at = notes.add(tone, glow, Some(source.clone()), words);
        marks.push(mark(scope, Some((tone, glow)), at));
    };
    // In reading order: the upmixer, a format it cannot play, its errors.
    if engine.is_some() {
        let upmix = snapshot
            .upmix
            .endpoints
            .iter()
            .find(|it| it.endpoint == lane);
        if let Some(line) = upmix.and_then(|it| upmix_line(t, it)) {
            let (tone, glow) = match line.word.tone {
                Meaning::Warning => (Tone::Wait, Glow::On),
                Meaning::Off => (Tone::On, Glow::Off),
                _ => (Tone::On, Glow::On),
            };
            let words = match line.reason {
                Some(reason) => format!("{}\n{reason}", line.word.label),
                None => line.word.label,
            };
            note(notes, tone, glow, words);
        }
    }
    if let Some(status) = status {
        if let Some(reason) = status.unsupported {
            note(
                notes,
                Tone::Wait,
                Glow::On,
                describe_unsupported(t, reason).to_owned(),
            );
        }
        let errors = chain_error_total(&status.chain_errors);
        if errors > 0 {
            let words = format!("{} {}", t.status.chain_errors, count(errors));
            note(notes, Tone::Fault, Glow::On, words);
        }
    }
    let format = if apps && lane == PASS_LANE {
        div().child(say(scope, SMALL, t.entrance.driver_only))
    } else {
        let under = match status {
            Some(status) => format_words(scope, status),
            // Off, what the input is for stands where its format will.
            None if !apps => div().children(
                t.endpoints
                    .get(usize::from(lane))
                    .map(|it| say(scope, SMALL, it.purpose)),
            ),
            None => div(),
        };
        format_parts(scope, status, under)
    };
    let key = (apps && lane != PASS_LANE).then(|| app_key(scope, lane).into_any_element());
    if apps
        && lane != PASS_LANE
        && let Some(why) = pickers_locked(t, snapshot)
    {
        let at = notes.add(Tone::Wait, Glow::On, None, why);
        marks.insert(0, lock_lamp(scope, Some(at)));
    }
    Channel {
        lane,
        name: if apps {
            lane_name(t, lane).into()
        } else {
            endpoint_name(t, lane).into()
        },
        format,
        key,
        marks,
        meter: Some(meter(scope, lane, status)),
    }
}

/// The ASIO input: the DAW, its rate, buffer, layout and underruns, or why
/// there is none.
pub(crate) fn asio(scope: &Scope, notes: &mut Notes, engine: Option<&EngineStatus>) -> Channel {
    let t = scope.t;
    let enabled = scope.snapshot.asio.enabled;
    let mut marks = Vec::new();
    let format = if !enabled {
        div().child(say(scope, SMALL, t.facts.off))
    } else if let Some(engine) = engine {
        let row = asio_line(t, engine.asio.as_ref());
        let source = Some(lamp_name(scope, ASIO));
        if let Some(words) = row.warning {
            let at = notes.add(Tone::Wait, Glow::On, source.clone(), words);
            marks.push(mark(scope, Some((Tone::Wait, Glow::On)), at));
        }
        if let Some(words) = row.fault {
            let at = notes.add(Tone::Fault, Glow::On, source, words);
            marks.push(mark(scope, Some((Tone::Fault, Glow::On)), at));
        }
        div()
            .flex()
            .flex_col()
            .gap(scope.px(2.))
            .child(say(scope, VALUE_IN, row.client.label))
            .children(row.details.into_iter().flat_map(|it| {
                [it.rate, it.buffer, it.layout, it.underruns].map(|line| say(scope, SMALL, line))
            }))
    } else {
        div().child(say(scope, SMALL, t.facts.on))
    };
    Channel {
        lane: ASIO,
        name: t.asio.into(),
        format,
        key: None,
        marks,
        meter: Some(meter(scope, ASIO, None)),
    }
}

/// A lane's app key (ADR 0043). Its ring is the lane's state in the lane's
/// colour (법칙 3): lit while the lane takes its app's sound, blinking while
/// it waits for it, dark otherwise. It opens the lane's row of apps; while
/// the engine runs it cannot be pressed but keeps its light.
fn app_key(scope: &Scope, lane: u16) -> IKey {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let view = lane_view(snapshot, lane);
    let locked = pickers_locked(t, snapshot);
    let running = scope.is_running();
    let open = scope.held.picking == Some(lane) && locked.is_none();
    let name: SharedString = match view {
        Some(view) if view.display_name.is_empty() => view.exe.clone().into(),
        Some(view) => view.display_name.clone().into(),
        None if lane == 0 => t.entrance.choose_app.into(),
        None => t.profile.none.into(),
    };
    let about = [
        view.map(|view| capture_state_word(t, view.state)),
        locked,
        Some(t.entrance.closed_app),
    ];
    let state = view.map(|view| view.state);
    IKey::new(scope, picker_key(lane), name)
        .beside()
        .detail(
            view.filter(|view| view.exe != view.display_name && !view.display_name.is_empty())
                .map(|view| view.exe.clone()),
        )
        .about(Some(
            about.into_iter().flatten().collect::<Vec<_>>().join(" "),
        ))
        .tone(Tone::Lane(lane))
        .lit(state == Some(CaptureState::Capturing))
        .wait(running && matches!(state, Some(CaptureState::Waiting | CaptureState::Running)))
        .down(open)
        .opens(open)
        .locked(scope.busy() || locked.is_some())
        .busy(
            scope.is_sending(
                |it| matches!(it, Intent::ChooseCaptureApp(choice) if choice.lane == lane),
            ),
        )
        .press(scope.turns(move |pedal, _| {
            pedal.picking = (!open).then_some(lane);
        }))
}

/// The row of apps an app key opened.
pub(crate) fn app_row(scope: &Scope, lane: u16, room: f32) -> Stateful<Div> {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let own = lane_view(snapshot, lane).map(|it| it.exe.as_str());
    let mut row = KeyRow::new(scope, format!("capture-apps-{lane}"), lane_name(t, lane))
        .columns(room)
        .locked(scope.busy());
    for (index, option) in picker_options(t, snapshot, lane).into_iter().enumerate() {
        let send = scope.sends(choose_app(lane, option.exe.clone()));
        let close = scope.turns(|pedal, _| pedal.picking = None);
        row = row.stop(
            Stop::new(
                format!("{}-{index}", picker_key(lane)),
                option.label,
                option.exe.as_deref() == own,
            )
            .off(option.blocked.is_some())
            .press(move |event, window, cx| {
                send(event, window, cx);
                close(event, window, cx);
            }),
            option.blocked.map(Into::into),
        );
    }
    group(scope, lane_name(t, lane)).child(row)
}

/// The inputs' channels, a row of the face for each kind of part.
pub(crate) fn channels(scope: &Scope, columns: Columns, list: Vec<Channel>, tall: f32) -> Div {
    let cell = |lane: u16| {
        div()
            .id(ElementId::NamedInteger("channel".into(), lane.into()))
            .flex_none()
            .w(scope.px(columns.input))
            .min_w(px(0.))
    };
    let line = || div().flex().gap(scope.px(columns.gap));
    let (mut names, mut formats, mut keys) = (line(), line(), line());
    let (mut marks, mut meters) = (line(), line());
    let has_keys = list.iter().any(|it| it.key.is_some());
    let has_marks = list.iter().any(|it| !it.marks.is_empty());
    let has_meters = list.iter().any(|it| it.meter.is_some());
    for channel in list {
        let lane = channel.lane;
        names = names.child(cell(lane).child(say(scope, LABEL.leading(1.3), channel.name)));
        formats = formats.child(cell(lane).child(channel.format));
        keys = keys.child(cell(lane).flex().children(channel.key));
        marks = marks.child(
            cell(lane)
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(scope.px(14.))
                .gap_y(scope.px(8.))
                .children(channel.marks),
        );
        meters = meters.child(cell(lane).children(channel.meter));
    }
    div()
        .flex_none()
        .w(scope.px(columns.inputs()))
        .flex()
        .flex_col()
        .child(names.pb(scope.px(8.)))
        .child(formats)
        .when(has_keys, |it| it.child(keys.pt(scope.px(12.))))
        // The row keeps its place while no light is on it, so the bar graphs
        // do not jump when one comes.
        .child(
            marks
                .min_h(scope.px(if has_meters || has_marks { 38. } else { 0. }))
                .items_center(),
        )
        .when(has_meters, |it| {
            it.child(meters.flex_1().min_h(scope.px(tall)))
        })
}
