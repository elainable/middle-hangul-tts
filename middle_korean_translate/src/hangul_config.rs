//! 중세국어를 어떤 발음으로 읽을지 정하는 설정 모듈입니다
//!
//! 옛 자모를 어떤 현대 자모로 읽을지, 이어적기를 할지 등을 코드에 박아두지 않고 이 설정에서 정합니다
//!
//! Default 는 설정을 바꾸기 전의 기존 동작과 같습니다

use std::collections::HashMap;

use crate::hangul_common::{hangul_middle::HangulMiddle, hangul_modern::HangulModern};

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SpeekConfig {
    /// 옛 초성 -> 현대 초성 (조합형 자모)
    pub cho_map: HashMap<char, char>,
    /// 옛 중성 -> 현대 중성 (조합형 자모)
    pub jung_map: HashMap<char, char>,
    /// 옛 종성 -> 현대 종성 (조합형 자모, None 이면 탈락)
    pub jong_map: HashMap<char, Option<char>>,

    /// 앞 글자의 종성을 뒤 글자의 초성 'ㅇ' 자리로 넘길지 정합니다
    pub sori_link: bool,
}

impl Default for SpeekConfig {
    fn default() -> Self {
        Self {
            cho_map: HashMap::from([
                ('ᅀ', 'ᄋ'), // ㅿ (반치음)       -> ㅇ
                ('ᄫ', 'ᄋ'), // ㅸ (가벼운비읍)   -> ㅇ
                ('ᅌ', 'ᄋ'), // ㆁ (옛이응)       -> ㅇ
                ('ᅙ', 'ᄋ'), // ㆆ (여린히읗)     -> ㅇ
                ('ᅇ', 'ᄋ'), // ㆀ (쌍이응)       -> ㅇ
                ('ᄡ', 'ᄊ'), // ㅄ                -> ㅆ (ᄡᆞᆯ -> 쌀)
                ('ᄲ', 'ᄈ'), // ㅽ                -> ㅃ
                ('ᄭ', 'ᄁ'), // ㅺ                -> ㄲ
                ('ᄯ', 'ᄄ'), // ㅼ                -> ㄸ
                ('ᄶ', 'ᄍ'), // ㅾ                -> ㅉ
            ]),
            jung_map: HashMap::from([
                ('ᆞ', 'ᅡ'), // ㆍ (아래아)        -> ㅏ
                ('ᆢ', 'ᅣ'), // ᆢ (쌍아래아)       -> ㅑ
                ('ᆡ', 'ᅢ'), // ㆎ (아래아+ㅣ)     -> ㅐ
            ]),
            jong_map: HashMap::from([
                ('ᇹ', None),     // ㆆ (여린히읗) -> 탈락
                ('ᇫ', Some('ᆺ')), // ㅿ (반치음)   -> ㅅ
                ('ᇰ', Some('ᆼ')), // ㆁ (옛이응)   -> ㅇ
                ('ᇙ', Some('ᆯ')), // ㅭ (ㄹ+ㆆ)    -> ㄹ
            ]),

            sori_link: true,
        }
    }
}

impl SpeekConfig {
    /// 원래 자모를 설정에 따라 현대한글로 바꿉니다
    ///
    /// 설정에 없는 옛 자모가 들어오면 에러를 돌려줍니다
    pub fn to_modern(&self, jamo: &HangulMiddle) -> Result<HangulModern, String> {
        let mapped = HangulMiddle::new(
            self.cho_map.get(&jamo.cho).copied().unwrap_or(jamo.cho),
            self.jung_map.get(&jamo.jung).copied().unwrap_or(jamo.jung),
            match jamo.jong {
                Some(jong) => self.jong_map.get(&jong).copied().unwrap_or(Some(jong)),
                None => None,
            },
        );

        mapped
            .to_modern()
            .ok_or_else(|| format!("'{}' 를 현대한글로 바꾸는 설정이 없습니다", jamo.to_spell()))
    }
}
