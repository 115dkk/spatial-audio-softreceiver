//! The pedal's parts (ADR 0046, 법칙 1, 10 and 12): each is a real part of a
//! real pedal. A part that can be used is a real control with a handle, a
//! role and the keyboard; one that cannot be used now is off and its light
//! is dark, and one held only while another intent is in flight keeps its
//! light.

mod choice;
mod dip;
mod hardware;
mod key;
mod keyart;
mod keyrow;
mod knob;
mod ladder;
mod led;
mod note;
mod print;
mod segment;
mod slide;
mod slot;

pub(crate) use choice::{Press, Stop, focus_of, focus_ring, near, travels};
pub(crate) use dip::{Lever, dip, dip_legend};
pub(crate) use hardware::{flow_arrow, footswitch, jack, nameplate, screw};
pub(crate) use key::{Cap, IKey, MKey};
pub(crate) use keyart::Mark;
pub(crate) use keyrow::KeyRow;
pub(crate) use knob::{Encoder, Rotary};
pub(crate) use ladder::ladder;
pub(crate) use led::{Glow, LedSize, blink, led, spill};
pub(crate) use note::{Notes, lock_lamp, mark};
pub(crate) use print::{
    BODY, FINE, LABEL, LEAD, NAME, SMALL, TITLE, Type, VALUE, facts, group, hairline, plain, rule,
    say, say_centred, spec, spec_long, spec_named, sub_group, tag, tape, tell,
};
pub(crate) use segment::readout;
pub(crate) use slide::Slide;
pub(crate) use slot::{Card, SlotOf, slot};
