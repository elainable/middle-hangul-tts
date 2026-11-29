use crate::hangul_common::{
    HANGUL_CHOSEONG_BASE, HANGUL_JONG_COUNT, HANGUL_JONGSEONG_BASE, HANGUL_JUNG_COUNT,
    HANGUL_MODERN_BASE, HANGUL_MODERN_JUNG_BASE, hangul_modern::HangulModern, is_choseong_modern,
    is_hangul_modern, is_jongseong_modern, is_jungseong_modern,
};

pub struct HangulMiddle {
    pub cho: char,
    pub jung: char,
    pub jong: Option<char>,
}

impl HangulMiddle {
    pub fn new(cho: char, jung: char, jong: Option<char>) -> Self {
        Self { cho, jung, jong }
    }

    pub fn to_modern(&self) -> Option<HangulModern> {
        if !is_choseong_modern(self.cho)
            || !is_jungseong_modern(self.jung)
            || !self.jong.is_none_or(is_jongseong_modern)
        {
            return None;
        }

        Some(HangulModern {
            cho: self.cho,
            jung: self.jung,
            jong: self.jong,
        })
    }
    pub fn to_spell(&self) -> String {
        if let Some(modern) = self.to_modern() {
            return modern.to_char().to_string();
        }

        let mut spell = String::from(self.cho);
        spell.push(self.jung);
        if let Some(jong) = self.jong {
            spell.push(jong);
        }
        spell
    }
}

impl TryFrom<char> for HangulMiddle {
    type Error = String;

    fn try_from(ch: char) -> Result<Self, String> {
        let code = ch as u32;

        if !is_hangul_modern(ch) {
            return Err(format!(
                "현대한글 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                ch
            ));
        }

        let offset = code - HANGUL_MODERN_BASE;
        let cho = offset / (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT);
        let jung = (offset % (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)) / HANGUL_JONG_COUNT;
        let jong = offset % HANGUL_JONG_COUNT;

        Ok(Self {
            cho: char::from_u32(HANGUL_CHOSEONG_BASE + cho).unwrap_or_default(),
            jung: char::from_u32(HANGUL_MODERN_JUNG_BASE + jung).unwrap_or_default(),
            jong: (jong != 0)
                .then(|| char::from_u32(HANGUL_JONGSEONG_BASE - 1 + jong).unwrap_or_default()),
        })
    }
}
