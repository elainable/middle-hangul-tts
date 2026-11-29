//! 한글을 분해하고 조합하는 모듈입니다
//!
//! 컴퓨터에서는 한글 1자를 utf8 같은 방식 기준으로
//! 초성 중성 종성을 분리하지 않고 총 1자로 보게됩니다
//!
//! 이 모듈은 그러한 저장 방식의 데이터를 초성 중성 종성으로 분리합니다

use crate::hangul_common::{jong_split, jong_to_cho};

/// 한글을 저장하는 하나의 구조입니다
///
/// rust 의 char 과는 다른 저장방식입니다
#[derive(Debug, Clone, Copy)]
pub struct HangulChar {
    pub cho: u32,
    pub jung: u32,
    pub jong: u32,
}

/// 한글의 유니코드중 '가' 의 유니코드 입니다
/// 한글 유니코드중 가장 앞에 위치합니다
pub const HANGUL_BASE: u32 = 0xAC00;

/// 한글의 유니코드중 '힣' 의 유니코드 입니다
/// 한글 유니코드중 가장 뒤에 위치합니다
pub const HANGUL_END: u32 = 0xD7A3;

/// 한글의 중성의 개수입니다
pub const HANGUL_JUNG_COUNT: u32 = 21;

/// 한글의 종성의 개수입니다
pub const HANGUL_JONG_COUNT: u32 = 28;

/// 초성의 유니코드 중 'ㄱ'의 유니코드입니다
/// 초성 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_CHOSEONG_BASE: u32 = 0x1100;

/// 초성의 유니코드 중 초성 채움 문자(Filler)의 유니코드입니다
/// 초성 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_CHOSEONG_END: u32 = 0x115F;

/// 중성의 유니코드 중 중성 채움 문자(Filler)의 유니코드입니다
/// 중성 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_JUNGSEONG_BASE: u32 = 0x1160;

/// 중성의 유니코드 중 'ㆍㅣ'의 유니코드입니다
/// 중성 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_JUNGSEONG_END: u32 = 0x11A7;

/// 종성의 유니코드 중 'ㄱ'의 유니코드입니다.
/// 종성 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_JONGSEONG_BASE: u32 = 0x11A8;

/// 종성의 유니코드 중 'ᇿ'의 유니코드입니다
/// 종성 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_JONGSEONG_END: u32 = 0x11FF;

/// 현대한글 초성의 유니코드 중 'ㅎ'의 유니코드입니다
/// 이 뒤로는 옛 초성입니다
pub const HANGUL_MODERN_CHO_END: u32 = 0x1112;

/// 현대한글 중성의 유니코드 중 'ㅏ'의 유니코드입니다
pub const HANGUL_MODERN_JUNG_BASE: u32 = 0x1161;

/// 현대한글 중성의 유니코드 중 'ㅣ'의 유니코드입니다
/// 이 뒤로는 옛 중성입니다
pub const HANGUL_MODERN_JUNG_END: u32 = 0x1175;

/// 현대한글 종성의 유니코드 중 'ㅎ'의 유니코드입니다
/// 이 뒤로는 옛 종성입니다
pub const HANGUL_MODERN_JONG_END: u32 = 0x11C2;

/// 호환용 한글 자모의 유니코드 중 'ㄱ'의 유니코드입니다
/// 할당된 호환용 한글 자모 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_COMPAT_JAMO_BASE: u32 = 0x3131;

/// 호환용 한글 자모의 유니코드 중 'ㆎ'의 유니코드입니다
/// 할당된 호환용 한글 자모 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_COMPAT_JAMO_END: u32 = 0x318E;

impl HangulChar {
    pub fn new(cho: u32, jung: u32, jong: u32) -> Self {
        Self { cho, jung, jong }
    }

    pub fn to_char(&self) -> char {
        let code = HANGUL_BASE
            + (self.cho * HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)
            + (self.jung * HANGUL_JONG_COUNT)
            + self.jong;
        char::from_u32(code).unwrap_or_default()
    }

    pub fn from_char(ch: char) -> Result<Self, String> {
        let code = ch as u32;

        if !(HANGUL_BASE..=HANGUL_END).contains(&code) {
            return Err(format!(
                "현대한글 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                ch
            ));
        }

        let hangul_offset = code - HANGUL_BASE;

        let cho = hangul_offset / (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT);
        let jung = (hangul_offset % (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)) / HANGUL_JONG_COUNT;
        let jong = hangul_offset % HANGUL_JONG_COUNT;

        Ok(Self { cho, jung, jong })
    }
}

impl HangulChar {
    pub fn sori_link(&mut self, other: &mut Self) -> Result<(), String> {
        if self.jong != 0 && self.jong != 21 && other.cho == 11 {
            // 겹받침은 뒤쪽 자음만 넘기고 앞쪽 자음은 받침으로 남깁니다 (닭이 -> 달기)
            if let Some((remain, cho)) = jong_split(self.jong) {
                other.cho = cho;
                self.jong = remain;
            } else {
                other.cho = jong_to_cho(self.jong)?;
                self.jong = 0;
            }
        }

        Ok(())
    }
}
