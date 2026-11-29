use crate::{hangul_common::hangul_middle::HangulMiddle, hangul_tone::HangulTone};

pub enum HangulToken {
    Wait,
    WaitLong,
    HangulTone(HangulTone),
    HangulMiddle(HangulMiddle),
}
