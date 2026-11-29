use crate::hangul_common::{
    HANGUL_CHOSEONG_BASE, HANGUL_JONG_COUNT, HANGUL_JONGSEONG_BASE, HANGUL_JUNG_COUNT,
    HANGUL_MODERN_BASE, HANGUL_MODERN_JUNG_BASE,
};

pub struct HangulModern {
    pub cho: char,
    pub jung: char,
    pub jong: Option<char>,
}

impl HangulModern {
    pub fn to_char(&self) -> char {
        let cho = self.cho as u32 - HANGUL_CHOSEONG_BASE;
        let jung = self.jung as u32 - HANGUL_MODERN_JUNG_BASE;
        let jong = self
            .jong
            .map_or(0, |c| c as u32 - HANGUL_JONGSEONG_BASE + 1);

        char::from_u32(
            HANGUL_MODERN_BASE + (cho * HANGUL_JUNG_COUNT + jung) * HANGUL_JONG_COUNT + jong,
        )
        .unwrap_or_default()
    }
}
