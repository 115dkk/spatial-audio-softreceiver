/// The meaning of a lamp or a line, independent of the skin's palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Off,
    On,
    Busy,
    Warning,
    Error,
}

/// A state in words, including faults supplied by the supervisor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub label: String,
    pub tone: Tone,
}

impl Word {
    pub(crate) fn new(label: impl Into<String>, tone: Tone) -> Self {
        Self {
            label: label.into(),
            tone,
        }
    }
}
