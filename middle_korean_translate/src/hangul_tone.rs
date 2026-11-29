#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum HangulTone {
    HIGH,
    LONG,
    LOW,
}

impl HangulTone {
    pub fn as_data(&self) -> (f32, f32) {
        match self {
            Self::HIGH => (1.05, 1.1),
            Self::LONG => (1.02, 0.9),
            Self::LOW => (1.0, 1.0),
        }
    }
}
