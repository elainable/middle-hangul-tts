//! 중세국어를 어떤 발음으로 읽을지 정하는 설정 모듈입니다
//!
//! 옛 자모를 어떤 현대 자모로 읽을지, 방점마다 얼마나 높고 빠르게 읽을지,
//! 이어적기를 할지 등을 코드에 박아두지 않고 이 설정에서 정합니다
//!
//! Default 는 설정을 바꾸기 전의 기존 동작과 같습니다

use std::collections::HashMap;

use crate::{hangul_char::HangulChar, hangul_char_speek::HangulTone, hangul_jamo::HangulJamo};

/// 방점 하나에 대한 말하기 톤과 속도입니다
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ToneData {
    pub pitch: f32, // 말하기 톤
    pub rate: f32,  // 말하기 속도
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SpeekConfig {
    /// 옛 초성 -> 현대 초성 (조합형 자모)
    pub cho_map: HashMap<char, char>,
    /// 옛 중성 -> 현대 중성 (조합형 자모)
    pub jung_map: HashMap<char, char>,
    /// 옛 종성 -> 현대 종성 (조합형 자모, None 이면 탈락)
    pub jong_map: HashMap<char, Option<char>>,

    pub tone_high: ToneData, // 높게 말하기 (.)
    pub tone_long: ToneData, // 길게 말하기 (:)
    pub tone_low: ToneData,  // 낮게 말하기 ( )

    /// 앞 글자의 종성을 뒤 글자의 초성 'ㅇ' 자리로 넘길지 정합니다
    pub sori_link: bool,
}

impl Default for SpeekConfig {
    fn default() -> Self {
        Self {
            cho_map: HashMap::from([
                ('\u{1140}', '\u{110B}'), // ㅿ (반치음)       -> ㅇ
                ('\u{112B}', '\u{110B}'), // ㅸ (가벼운비읍)   -> ㅇ
                ('\u{114C}', '\u{110B}'), // ㆁ (옛이응)       -> ㅇ
                ('\u{1159}', '\u{110B}'), // ㆆ (여린히읗)     -> ㅇ
                ('\u{1121}', '\u{110A}'), // ㅄ                -> ㅆ (ᄡᆞᆯ -> 쌀)
                ('\u{1132}', '\u{1108}'), // ㅽ                -> ㅃ
                ('\u{112D}', '\u{1101}'), // ㅺ                -> ㄲ
                ('\u{112F}', '\u{1104}'), // ㅼ                -> ㄸ
                ('\u{1136}', '\u{110D}'), // ㅾ                -> ㅉ
            ]),
            jung_map: HashMap::from([
                ('\u{119E}', '\u{1161}'), // ㆍ (아래아)       -> ㅏ
                ('\u{11A2}', '\u{1163}'), // ᆢ (쌍아래아)     -> ㅑ
            ]),
            jong_map: HashMap::from([
                ('\u{11F9}', None),             // ㆆ (여린히읗) -> 탈락
                ('\u{11EB}', Some('\u{11BA}')), // ㅿ (반치음)   -> ㅅ
                ('\u{11F0}', Some('\u{11BC}')), // ㆁ (옛이응)   -> ㅇ
                ('\u{11D9}', Some('\u{11AF}')), // ㅭ (ㄹ+ㆆ)    -> ㄹ
            ]),

            tone_high: ToneData {
                pitch: 1.05,
                rate: 1.1,
            },
            tone_long: ToneData {
                pitch: 1.02,
                rate: 0.9,
            },
            tone_low: ToneData {
                pitch: 1.00,
                rate: 1.0,
            },

            sori_link: true,
        }
    }
}

impl SpeekConfig {
    pub fn tone_data(&self, tone: &HangulTone) -> ToneData {
        match tone {
            HangulTone::HIGH => self.tone_high,
            HangulTone::LONG => self.tone_long,
            HangulTone::LOW => self.tone_low,
        }
    }

    /// 원래 자모를 설정에 따라 현대한글로 바꿉니다
    ///
    /// 설정에 없는 옛 자모가 들어오면 에러를 돌려줍니다
    pub fn to_modern(&self, jamo: &HangulJamo) -> Result<HangulChar, String> {
        let mapped = HangulJamo::new(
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
