#![forbid(unsafe_code)]

//! Source-format adapters. Every adapter writes [`SceneBlock`]s (ADR 0010).
//!
//! | adapter | input | block |
//! | --- | --- | --- |
//! | [`pcm::PcmDecoder`] | interleaved PCM bytes | `rate / 100` frames (10 ms), or the complete frames so far on [`Decoders::emit_buffered`] |
//! | [`ddp::DdpDecoder`] | E-AC-3 bursts | 1536 frames total, split at OAMD updates/ramps |
//! | [`mat::MatPcmFront`] | uncompressed MAT | two 480-sample sections, split at buffer and OAMD boundaries |
//! | [`truehd::TrueHdDecoder`] | raw TrueHD or MLP in MAT | decoder-reported frames, split at buffer and OAMD boundaries |
//!
//! [`Decoders`] holds all of them, created once with every buffer they will
//! need, and switches between them on a format change without allocating.
//! Each adapter lends its own buffers to the scene it emits; the scene is valid
//! until the callback returns.
//!
//! The E-AC-3 adapter's upstream decoder allocates per frame, so it runs in two
//! halves (ADR 0031): [`FrontDecoders`] decodes on the decode thread into a
//! [`Decoded`], and [`Decoders::place_deferred`] writes the scenes on the
//! capture thread. [`Decoders::deferred`] tells the caller which codecs take
//! that route; [`ddp::DdpDecoder`] keeps both halves in one place for offline
//! callers.

pub mod ddp;
pub mod direct;
pub mod mat;
pub mod mat_frame;
pub mod mat_objects;
pub mod mat_probe;
pub mod pcm;
mod scene;
mod timeline;
pub mod truehd;

use bitstream::Burst;
use ssr_types::{BitstreamCodec, SceneBlock, SceneLayoutTable, SourceFormat};

pub use scene::SceneBuffers;

/// Source-rate frames one delivery normally places at once for `format`.
///
/// PCM is delivered in one 10 ms chunk. AC-3/E-AC-3/JOC normally carries one
/// 1536-sample access unit per IEC 61937 burst. TrueHD (including MLP in MAT) normally carries
/// one 20 ms MAT period plus one 1/1200-second access unit retained from the
/// previous delivery; `encoded_rate` is the decoded audio sample rate.
///
/// A delivery can be larger: a raw TrueHD job can carry several MAT periods,
/// one capture-thread iteration can collect several deliveries, and a flush can
/// emit more. Blocks beyond the upmix stage's depth then miss, are counted in
/// `missed_blocks`, play the same fallback as any late block, and do not change
/// the stage delay. Unsupported codecs return 0 because they never reach upmix.
pub fn nominal_frames_per_delivery(format: &SourceFormat) -> usize {
    match format {
        SourceFormat::Pcm(pcm) => pcm.sample_rate as usize / 100,
        SourceFormat::Bitstream(stream) => match stream.codec {
            BitstreamCodec::Ac3 | BitstreamCodec::Eac3 | BitstreamCodec::Eac3Joc => 1536,
            BitstreamCodec::TrueHd | BitstreamCodec::Mat20 | BitstreamCodec::Mat21 => {
                let rate = stream.encoded_rate as usize;
                let mlp = rate / 50 + rate / 1200;
                // MAT can switch syntax without a format change, even when
                // the format does not announce an encoded rate.
                if stream.codec == BitstreamCodec::TrueHd {
                    mlp
                } else {
                    mlp.max(2 * mat::FRAMES)
                }
            }
            BitstreamCodec::Dts | BitstreamCodec::DtsHd | BitstreamCodec::Other(_) => 0,
        },
    }
}

/// Largest supported PCM scene block: 192 kHz x 10 ms.
pub const MAX_SCENE_FRAMES: usize = 1920;

/// Sizes every adapter allocates for up front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeConfig {
    /// Largest scene block any adapter may emit, in frames.
    pub max_frames: usize,
    /// Channel orders used when PCM has a zero WAVE channel mask.
    pub direct: direct::DirectLayouts,
}

impl Default for DecodeConfig {
    fn default() -> Self {
        Self {
            max_frames: MAX_SCENE_FRAMES,
            direct: direct::DirectLayouts::default(),
        }
    }
}

/// Why an adapter refused input. Every variant is `Copy` and carries only
/// static text, so returning one from a real-time push never allocates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// The format-change record names a codec no adapter decodes.
    #[error("no decoder handles {0:?}")]
    UnsupportedCodec(ssr_types::BitstreamCodec),
    /// The stream is valid but uses something this adapter does not support.
    #[error("unsupported {codec} stream: {detail}")]
    Unsupported {
        codec: &'static str,
        detail: &'static str,
    },
    #[error("the {codec} payload is corrupt: {detail}")]
    Corrupt {
        codec: &'static str,
        detail: &'static str,
    },
    /// PCM with channel mask zero whose channel count has no direct layout
    /// ([`direct::DirectLayouts`]); the caller can set one for that count.
    #[error("PCM with channel mask 0 has no direct layout for {0} channels")]
    NoDirectLayout(u16),
    #[error("data arrived before any format was selected")]
    NoFormat,
    /// Data of the wrong kind for the selected route (PCM in a bitstream epoch
    /// or the reverse).
    #[error("{0}")]
    WrongRoute(&'static str),
    /// The decode thread has not returned the deliveries queued before this
    /// burst, so the burst was dropped.
    #[error("the decode thread is behind; the burst was dropped")]
    DecoderBehind,
}

/// Logical codecs whose adapter decodes on the decode thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeferredCodec {
    /// E-AC-3 (DD+), with JOC objects when present.
    Ddp,
    /// TrueHD/MLP, raw or carried inside MAT 2.x.
    TrueHd,
    MatPcm,
}

/// Which part of an IEC 61937-9 MAT payload a decode job carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatPart {
    /// The complete MAT payload (early decoding disabled).
    Whole,
    /// The first content span, available when the middle marker arrives.
    First,
    /// The second content span, available when the burst completes.
    Rest,
}

/// Early MLP jobs carry marker-free content. Early PCM jobs split at the
/// second check, retaining the header and checks for validation. Whole jobs
/// carry an entire payload in codec byte order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeferredInput {
    Ddp,
    TrueHdRaw,
    TrueHdMat(MatPart),
    MatPcm(MatPart),
}

impl DeferredInput {
    pub fn codec(self) -> DeferredCodec {
        match self {
            Self::Ddp => DeferredCodec::Ddp,
            Self::MatPcm(_) => DeferredCodec::MatPcm,
            Self::TrueHdRaw | Self::TrueHdMat(_) => DeferredCodec::TrueHd,
        }
    }
}

/// How the engine feeds the selected adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Data records go straight to [`Decoders::push_pcm`].
    Pcm,
    /// Data records go through `bitstream::Deframer`, bursts to
    /// [`Decoders::push_burst`], or, while [`Decoders::deferred`] names a
    /// codec, to the decode thread and back through
    /// [`Decoders::place_deferred`].
    Bitstream,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Active {
    None,
    Pcm,
    Ddp,
    TrueHdRaw,
    Mat,
}

/// Every adapter, preallocated; one is active at a time. For codecs that
/// decode on the decode thread this holds the capture-thread half only.
#[derive(Debug)]
pub struct Decoders {
    pcm: pcm::PcmDecoder,
    ddp: ddp::DdpBack,
    truehd: truehd::TrueHdBack,
    mat_pcm: mat::MatPcmBack,
    pcm_in_mat: bool,
    active: Active,
    epoch: u32,
}

impl Decoders {
    pub fn new(config: DecodeConfig) -> Self {
        Self {
            pcm: pcm::PcmDecoder::new(config),
            ddp: ddp::DdpBack::new(config),
            truehd: truehd::TrueHdBack::new(config),
            mat_pcm: mat::MatPcmBack::new(config),
            pcm_in_mat: false,
            active: Active::None,
            epoch: 0,
        }
    }

    /// Activates the adapter for `format` (a format-change record), resetting
    /// it. Does not allocate.
    pub fn select(&mut self, format: &SourceFormat, epoch: u32) -> Result<Route, DecodeError> {
        use ssr_types::BitstreamCodec as C;
        self.epoch = epoch;
        let (active, route) = match format {
            SourceFormat::Pcm(p) => {
                self.pcm.configure(*p)?;
                (Active::Pcm, Route::Pcm)
            }
            SourceFormat::Bitstream(b) => match b.codec {
                C::TrueHd => (Active::TrueHdRaw, Route::Bitstream),
                C::Mat20 | C::Mat21 => (Active::Mat, Route::Bitstream),
                C::Eac3 | C::Eac3Joc => (Active::Ddp, Route::Bitstream),
                other => {
                    self.active = Active::None;
                    return Err(DecodeError::UnsupportedCodec(other));
                }
            },
        };
        self.active = active;
        self.reset();
        Ok(route)
    }

    pub fn push_pcm(
        &mut self,
        bytes: &[u8],
        qpc: u64,
        out: &mut dyn FnMut(&SceneBlock<'_>),
    ) -> Result<(), DecodeError> {
        match self.active {
            Active::Pcm => self.pcm.push(bytes, qpc, self.epoch, out),
            Active::None => Err(DecodeError::NoFormat),
            _ => Err(DecodeError::WrongRoute("PCM data in a bitstream epoch")),
        }
    }

    /// Decodes a complete burst. `qpc` is the source-clock time of its first
    /// carrier byte (the IEC 61937 Pa preamble at [`Burst::start`]), not the
    /// payload completion time or the enclosing ABI record's end timestamp.
    /// The adapter carries this timestamp into the emitted scene. A burst of a
    /// codec that decodes on the decode thread ([`Self::deferred`]) is refused.
    pub fn push_burst(
        &mut self,
        _burst: &Burst<'_>,
        _qpc: u64,
        _out: &mut dyn FnMut(&SceneBlock<'_>),
    ) -> Result<(), DecodeError> {
        match self.active {
            Active::Ddp => Err(DecodeError::WrongRoute(
                "an E-AC-3 burst decodes on the decode thread",
            )),
            Active::TrueHdRaw | Active::Mat => Err(DecodeError::WrongRoute(
                "a TrueHD/MAT burst decodes on the decode thread",
            )),
            Active::None => Err(DecodeError::NoFormat),
            Active::Pcm => Err(DecodeError::WrongRoute("a burst in a PCM epoch")),
        }
    }

    /// `Some` while the active adapter decodes on the decode thread. The chain
    /// then copies the burst into a job instead of calling [`Self::push_burst`].
    /// For MAT this gives the default fixed-record route; the capture thread
    /// overrides it per burst when [`mat::starts_as_pcm`] matches.
    pub fn deferred(&self) -> Option<DeferredInput> {
        match self.active {
            Active::Ddp => Some(DeferredInput::Ddp),
            Active::TrueHdRaw => Some(DeferredInput::TrueHdRaw),
            Active::Mat => Some(DeferredInput::TrueHdMat(MatPart::Whole)),
            Active::None | Active::Pcm => None,
        }
    }

    /// The active adapter's fixed layout table. MAT follows the last placed delivery.
    pub fn layout(&self) -> &SceneLayoutTable {
        match self.active {
            Active::Pcm => self.pcm.layout(),
            Active::Ddp => self.ddp.layout(),
            Active::Mat if self.pcm_in_mat => self.mat_pcm.layout(),
            Active::TrueHdRaw | Active::Mat => self.truehd.layout(),
            Active::None => &SceneLayoutTable::EMPTY,
        }
    }

    /// Places one decoded delivery into scenes, with the same `qpc` meaning as
    /// [`Self::push_burst`]. `epoch` is the one the burst was queued in (an
    /// adapter half resets itself when it changes). `Err(WrongRoute)` unless
    /// the active adapter is the one that decoded it. A delivery that carries
    /// an upstream error returns it, after the capture-side checks of the
    /// groups decoded before it. Errors reset the active adapter's
    /// capture-thread half; the caller resets the decode-thread half. Does not
    /// allocate.
    pub fn place_deferred(
        &mut self,
        decoded: &Decoded,
        qpc: u64,
        epoch: u32,
        out: &mut dyn FnMut(&SceneBlock<'_>),
    ) -> Result<(), DecodeError> {
        // Switch on collection, not submission: earlier jobs may still be in flight.
        if self.active == Active::Mat
            && self.pcm_in_mat != (decoded.codec == Some(DeferredCodec::MatPcm))
        {
            self.reset();
            self.pcm_in_mat = decoded.codec == Some(DeferredCodec::MatPcm);
        }
        match (self.active, decoded.codec) {
            (Active::Mat, Some(DeferredCodec::MatPcm)) => {
                self.mat_pcm.place(&decoded.mat_pcm, qpc, epoch, out)
            }
            (Active::Ddp, Some(DeferredCodec::Ddp)) => {
                self.ddp.place(&decoded.ddp, qpc, epoch, out)
            }
            (Active::TrueHdRaw | Active::Mat, Some(DeferredCodec::TrueHd)) => {
                self.truehd.place(&decoded.truehd, qpc, epoch, out)
            }
            _ => Err(DecodeError::WrongRoute(
                "a decoded delivery for a codec the active adapter does not decode",
            )),
        }
    }

    /// Emits the complete PCM frames received so far as a short scene (see
    /// [`pcm::PcmDecoder::emit_buffered`]); burst decoders emit whole bursts and
    /// hold nothing to emit. Does not allocate.
    pub fn emit_buffered(&mut self, out: &mut dyn FnMut(&SceneBlock<'_>)) {
        if self.active == Active::Pcm {
            self.pcm.emit_buffered(out);
        }
    }

    /// Emits buffered complete input at an orderly stream end. Only PCM holds
    /// a sub-block remainder; burst decoders have already emitted complete bursts.
    pub fn flush(&mut self, out: &mut dyn FnMut(&SceneBlock<'_>)) -> Result<(), DecodeError> {
        match self.active {
            Active::Pcm => self.pcm.flush(out),
            Active::Ddp | Active::TrueHdRaw | Active::Mat | Active::None => Ok(()),
        }
    }

    /// Drops buffered state of the active adapter (overrun, discontinuity).
    /// For a deferred codec this is the capture-thread half only.
    pub fn reset(&mut self) {
        match self.active {
            Active::Pcm => self.pcm.reset(),
            Active::Ddp => self.ddp.reset(),
            Active::TrueHdRaw => self.truehd.reset(),
            Active::Mat => {
                self.truehd.reset();
                self.mat_pcm.reset();
                self.pcm_in_mat = false;
            }
            Active::None => {}
        }
    }
}

/// One lane's decode-thread halves. Lives on the decode thread and may
/// allocate.
#[derive(Debug)]
pub struct FrontDecoders {
    ddp: ddp::DdpFront,
    truehd: truehd::TrueHdFront,
    mat_storage: Box<[u8; mat_frame::MAT_CONTENT_BYTES]>,
    mat_sync: MatSync,
    mat_pcm: mat::MatPcmFront,
    pcm_in_mat: bool,
}

#[derive(Debug, Default)]
struct MatSync {
    word: [u8; 4],
    received: usize,
    found: bool,
}

impl MatSync {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn push(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.received < self.word.len() {
                self.word[self.received] = byte;
                self.received += 1;
            } else {
                self.word.copy_within(1.., 0);
                self.word[3] = byte;
            }
            if self.received == self.word.len() && self.word == [0xf8, 0x72, 0x6f, 0xba] {
                self.found = true;
            }
        }
    }
}

impl Default for FrontDecoders {
    fn default() -> Self {
        Self::new()
    }
}

impl FrontDecoders {
    pub fn new() -> Self {
        Self {
            ddp: ddp::DdpFront::new(),
            truehd: truehd::TrueHdFront::new(),
            mat_storage: Box::new([0; mat_frame::MAT_CONTENT_BYTES]),
            mat_sync: MatSync::default(),
            mat_pcm: mat::MatPcmFront::new(),
            pcm_in_mat: false,
        }
    }

    /// Forgets the cross-frame state of every decode-thread half.
    pub fn reset(&mut self) {
        self.ddp.reset();
        self.mat_pcm.reset();
        self.pcm_in_mat = false;
        self.truehd.reset();
        self.mat_sync.reset();
    }

    /// Decodes one burst payload of `codec` into `into`. On error the codec's
    /// half is reset, and `into` still carries the groups decoded before the
    /// failure and the error (see [`ddp::DdpFront::decode`]), to be placed
    /// like any delivery: [`Decoders::place_deferred`] returns the error.
    pub fn decode(
        &mut self,
        input: DeferredInput,
        payload: &[u8],
        into: &mut Decoded,
    ) -> Result<(), DecodeError> {
        into.clear();
        let pcm = matches!(input, DeferredInput::MatPcm(_));
        if self.pcm_in_mat != pcm {
            if pcm {
                self.truehd.reset();
                self.mat_sync.reset();
            } else {
                self.mat_pcm.reset();
            }
            self.pcm_in_mat = pcm;
        }
        let result = match input {
            DeferredInput::MatPcm(part) => self.mat_pcm.decode(part, payload, &mut into.mat_pcm),
            DeferredInput::Ddp => self.ddp.decode(payload, &mut into.ddp),
            DeferredInput::TrueHdRaw => self.truehd.decode(payload, &mut into.truehd),
            DeferredInput::TrueHdMat(MatPart::Whole) => {
                let burst = Burst {
                    data_type: bitstream::DataType::Mat,
                    pc: 22,
                    payload,
                    start: 0,
                };
                match mat_frame::extract(&burst, &mut self.mat_storage)? {
                    mat_frame::MatPayload::TrueHd(content) => {
                        self.truehd.decode(content, &mut into.truehd)
                    }
                    mat_frame::MatPayload::Unknown(_) => Err(unknown_mat()),
                }
            }
            DeferredInput::TrueHdMat(MatPart::First) => {
                self.mat_sync.reset();
                self.mat_sync.push(payload);
                self.truehd.decode(payload, &mut into.truehd)
            }
            DeferredInput::TrueHdMat(MatPart::Rest) => {
                self.mat_sync.push(payload);
                if self.mat_sync.found {
                    self.truehd.decode(payload, &mut into.truehd)
                } else {
                    Err(unknown_mat())
                }
            }
        };
        into.codec = Some(input.codec());
        result
    }
}

/// One delivery's decoded frames, by codec. Created, filled and dropped on the
/// decode thread only; the capture thread borrows it.
#[derive(Debug, Default)]
pub struct Decoded {
    codec: Option<DeferredCodec>,
    ddp: ddp::DdpDecoded,
    truehd: truehd::TrueHdDecoded,
    mat_pcm: mat::MatPcmDecoded,
}

fn unknown_mat() -> DecodeError {
    DecodeError::Unsupported {
        codec: "MAT 2.x",
        detail: "no TrueHD major sync in fixed-record MAT",
    }
}

impl Decoded {
    pub fn new() -> Self {
        Self {
            codec: None,
            ddp: ddp::DdpDecoded::new(),
            truehd: truehd::TrueHdDecoded::new(),
            mat_pcm: mat::MatPcmDecoded::default(),
        }
    }

    /// Drops the frames held (this frees them; call it on the decode thread).
    pub fn clear(&mut self) {
        self.codec = None;
        self.ddp.clear();
        self.truehd.clear();
        self.mat_pcm.clear();
    }

    /// The codec that filled this delivery, `None` while it is empty.
    pub fn codec(&self) -> Option<DeferredCodec> {
        self.codec
    }

    /// Source frames this delivery holds (at the codec's rate); 0 when empty.
    pub fn frames(&self) -> usize {
        match self.codec {
            Some(DeferredCodec::Ddp) => self.ddp.frames(),
            Some(DeferredCodec::MatPcm) => self.mat_pcm.frames(),
            Some(DeferredCodec::TrueHd) => self.truehd.frames(),
            None => 0,
        }
    }

    /// [`Self::frames`] at the 48 kHz mix rate, rounded up: the timeline
    /// frames the delivery would have filled.
    pub fn frames_at_mix_rate(&self) -> u64 {
        match self.codec {
            Some(DeferredCodec::Ddp) => self.ddp.frames_at_mix_rate(),
            Some(DeferredCodec::MatPcm) => self.mat_pcm.frames() as u64,
            Some(DeferredCodec::TrueHd) => self.truehd.frames_at_mix_rate(),
            None => 0,
        }
    }
}
