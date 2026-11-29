//! 옛한글을 포함한 한글 음절을 원래 자모 그대로 담는 모듈입니다
//!
//! 현대한글로 바꾸기 전의 표기를 끝까지 보존해서
//! 어떤 발음으로 읽을지는 마지막에 설정(SpeekConfig)이 정하도록 합니다

use crate::hangul_char::{
    HANGUL_BASE, HANGUL_CHOSEONG_BASE, HANGUL_END, HANGUL_JONG_COUNT, HANGUL_JONGSEONG_BASE,
    HANGUL_JUNG_COUNT, HANGUL_MODERN_CHO_END, HANGUL_MODERN_JONG_END, HANGUL_MODERN_JUNG_BASE,
    HANGUL_MODERN_JUNG_END, HangulChar,
};

/// 초성, 중성, 종성을 조합형 자모(U+1100 ~ U+11FF) 그대로 담는 음절입니다
///
/// HangulChar 와 달리 현대한글에 없는 자모(ㅿ, ㆍ, ㆁ 등)도 담을 수 있습니다
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HangulJamo {
    pub cho: char,
    pub jung: char,
    pub jong: Option<char>,
}

impl HangulJamo {
    pub fn new(cho: char, jung: char, jong: Option<char>) -> Self {
        Self { cho, jung, jong }
    }

    /// 현대한글 완성형 음절을 조합형 자모로 분해합니다
    pub fn from_syllable(ch: char) -> Result<Self, String> {
        let code = ch as u32;

        if !(HANGUL_BASE..=HANGUL_END).contains(&code) {
            return Err(format!(
                "현대한글 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                ch
            ));
        }

        let offset = code - HANGUL_BASE;
        let cho = offset / (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT);
        let jung = (offset % (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)) / HANGUL_JONG_COUNT;
        let jong = offset % HANGUL_JONG_COUNT;

        Ok(Self {
            cho: jamo(HANGUL_CHOSEONG_BASE + cho),
            jung: jamo(HANGUL_MODERN_JUNG_BASE + jung),
            jong: (jong != 0).then(|| jamo(HANGUL_JONGSEONG_BASE - 1 + jong)),
        })
    }

    /// 현대한글 자모로만 이루어져 있으면 HangulChar 로 바꿉니다
    ///
    /// 옛 자모가 섞여 있으면 None 을 돌려줍니다
    pub fn to_modern(&self) -> Option<HangulChar> {
        let cho = self.cho as u32;
        let jung = self.jung as u32;

        if !(HANGUL_CHOSEONG_BASE..=HANGUL_MODERN_CHO_END).contains(&cho)
            || !(HANGUL_MODERN_JUNG_BASE..=HANGUL_MODERN_JUNG_END).contains(&jung)
        {
            return None;
        }

        let jong = match self.jong {
            None => 0,
            Some(c) if (HANGUL_JONGSEONG_BASE..=HANGUL_MODERN_JONG_END).contains(&(c as u32)) => {
                c as u32 - (HANGUL_JONGSEONG_BASE - 1)
            }
            Some(_) => return None,
        };

        Some(HangulChar::new(
            cho - HANGUL_CHOSEONG_BASE,
            jung - HANGUL_MODERN_JUNG_BASE,
            jong,
        ))
    }

    /// 화면에 보여줄 원래 표기를 만듭니다
    ///
    /// 현대한글이면 완성형 1자로, 옛 자모가 섞여 있으면 조합형 자모를 이어서 돌려줍니다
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

/// 호환용 자모(ㄱ, ㅿ 등 단독으로 쓰는 글자)를 조합형 초성으로 바꿉니다
///
/// 호환용 자모는 뒤의 중성과 조합되지 않기 때문에 초성 자리에 오면 바꿔줘야 합니다
pub fn compat_to_choseong(ch: char) -> Option<char> {
    Some(match ch {
        'ㄱ' => '\u{1100}',
        'ㄲ' => '\u{1101}',
        'ㄴ' => '\u{1102}',
        'ㄷ' => '\u{1103}',
        'ㄸ' => '\u{1104}',
        'ㄹ' => '\u{1105}',
        'ㅁ' => '\u{1106}',
        'ㅂ' => '\u{1107}',
        'ㅃ' => '\u{1108}',
        'ㅅ' => '\u{1109}',
        'ㅆ' => '\u{110A}',
        'ㅇ' => '\u{110B}',
        'ㅈ' => '\u{110C}',
        'ㅉ' => '\u{110D}',
        'ㅊ' => '\u{110E}',
        'ㅋ' => '\u{110F}',
        'ㅌ' => '\u{1110}',
        'ㅍ' => '\u{1111}',
        'ㅎ' => '\u{1112}',
        '\u{3178}' => '\u{112B}', // ㅸ (가벼운비읍)
        '\u{317F}' => '\u{1140}', // ㅿ (반치음)
        '\u{3181}' => '\u{114C}', // ㆁ (옛이응)
        '\u{3186}' => '\u{1159}', // ㆆ (여린히읗)
        _ => return None,
    })
}

/// 범위가 이미 확인된 코드값을 char 로 바꿉니다
fn jamo(code: u32) -> char {
    char::from_u32(code).unwrap_or_default()
}
