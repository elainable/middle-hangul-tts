pub mod hangul_middle;
pub mod hangul_modern;

/// 한글의 유니코드중 '가' 의 유니코드 입니다
/// 한글 유니코드중 가장 앞에 위치합니다
pub const HANGUL_MODERN_BASE: u32 = 0xAC00;

/// 한글의 유니코드중 '힣' 의 유니코드 입니다
/// 한글 유니코드중 가장 뒤에 위치합니다
pub const HANGUL_MODERN_END: u32 = 0xD7A3;

pub fn is_hangul_modern(ch: char) -> bool {
    ch as u32 >= HANGUL_MODERN_BASE && ch as u32 <= HANGUL_MODERN_END
}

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

pub fn is_choseong(ch: char) -> bool {
    ch as u32 >= HANGUL_CHOSEONG_BASE && ch as u32 <= HANGUL_CHOSEONG_END
}

/// 중성의 유니코드 중 중성 채움 문자(Filler)의 유니코드입니다
/// 중성 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_JUNGSEONG_BASE: u32 = 0x1160;

/// 중성의 유니코드 중 'ㆍㅣ'의 유니코드입니다
/// 중성 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_JUNGSEONG_END: u32 = 0x11A7;

pub fn is_jungseong(ch: char) -> bool {
    ch as u32 >= HANGUL_JUNGSEONG_BASE && ch as u32 <= HANGUL_JUNGSEONG_END
}

/// 종성의 유니코드 중 'ㄱ'의 유니코드입니다.
/// 종성 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_JONGSEONG_BASE: u32 = 0x11A8;

/// 종성의 유니코드 중 'ᇿ'의 유니코드입니다
/// 종성 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_JONGSEONG_END: u32 = 0x11FF;

pub fn is_jongseong(ch: char) -> bool {
    ch as u32 >= HANGUL_JONGSEONG_BASE && ch as u32 <= HANGUL_JONGSEONG_END
}

/// 현대한글 초성의 유니코드 중 'ㅎ'의 유니코드입니다
/// 이 뒤로는 옛 초성입니다
pub const HANGUL_MODERN_CHO_END: u32 = 0x1112;

pub fn is_choseong_modern(ch: char) -> bool {
    ch as u32 >= HANGUL_CHOSEONG_BASE && ch as u32 <= HANGUL_MODERN_CHO_END
}

/// 현대한글 중성의 유니코드 중 'ㅏ'의 유니코드입니다
pub const HANGUL_MODERN_JUNG_BASE: u32 = 0x1161;

/// 현대한글 중성의 유니코드 중 'ㅣ'의 유니코드입니다
/// 이 뒤로는 옛 중성입니다
pub const HANGUL_MODERN_JUNG_END: u32 = 0x1175;

pub fn is_jungseong_modern(ch: char) -> bool {
    ch as u32 >= HANGUL_MODERN_JUNG_BASE && ch as u32 <= HANGUL_MODERN_JUNG_END
}

/// 현대한글 종성의 유니코드 중 'ㅎ'의 유니코드입니다
/// 이 뒤로는 옛 종성입니다
pub const HANGUL_MODERN_JONG_END: u32 = 0x11C2;

pub fn is_jongseong_modern(ch: char) -> bool {
    ch as u32 >= HANGUL_JONGSEONG_BASE && ch as u32 <= HANGUL_MODERN_JONG_END
}

/// 호환용 한글 자모의 유니코드 중 'ㄱ'의 유니코드입니다
/// 할당된 호환용 한글 자모 유니코드 중 가장 앞에 위치합니다
pub const HANGUL_COMPAT_JAMO_BASE: u32 = 0x3131;

/// 호환용 한글 자모의 유니코드 중 'ㆎ'의 유니코드입니다
/// 할당된 호환용 한글 자모 유니코드 중 가장 뒤에 위치합니다
pub const HANGUL_COMPAT_JAMO_END: u32 = 0x318E;

pub fn is_compat_jamo(ch: char) -> bool {
    ch as u32 >= HANGUL_COMPAT_JAMO_BASE && ch as u32 <= HANGUL_COMPAT_JAMO_END
}

pub fn jong_to_cho(jong: u32) -> Result<u32, String> {
    Ok(match jong {
        1 => 0,   // 'ㄱ' -> 'ㄱ'
        2 => 1,   // 'ㄲ' -> 'ㄲ'
        4 => 2,   // 'ㄴ' -> 'ㄴ'
        7 => 3,   // 'ㄷ' -> 'ㄷ'
        8 => 5,   // 'ㄹ' -> 'ㄹ'
        16 => 6,  // 'ㅁ' -> 'ㅁ'
        17 => 7,  // 'ㅂ' -> 'ㅂ'
        19 => 9,  // 'ㅅ' -> 'ㅅ'
        20 => 10, // 'ㅆ' -> 'ㅆ'
        22 => 12, // 'ㅈ' -> 'ㅈ'
        23 => 14, // 'ㅊ' -> 'ㅊ'
        24 => 15, // 'ㅋ' -> 'ㅋ'
        25 => 16, // 'ㅌ' -> 'ㅌ'
        26 => 17, // 'ㅍ' -> 'ㅍ'
        27 => 18, // 'ㅎ' -> 'ㅎ'
        _ => {
            return Err(format!(
                "종성을 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                jong
            ));
        }
    })
}

pub fn jong_split(jong: u32) -> Option<(u32, u32)> {
    Some(match jong {
        3 => (1, 9),   // 'ㄳ' -> 'ㄱ' + 'ㅅ'
        5 => (4, 12),  // 'ㄵ' -> 'ㄴ' + 'ㅈ'
        6 => (4, 18),  // 'ㄶ' -> 'ㄴ' + 'ㅎ'
        9 => (8, 0),   // 'ㄺ' -> 'ㄹ' + 'ㄱ'
        10 => (8, 6),  // 'ㄻ' -> 'ㄹ' + 'ㅁ'
        11 => (8, 7),  // 'ㄼ' -> 'ㄹ' + 'ㅂ'
        12 => (8, 9),  // 'ㄽ' -> 'ㄹ' + 'ㅅ'
        13 => (8, 16), // 'ㄾ' -> 'ㄹ' + 'ㅌ'
        14 => (8, 17), // 'ㄿ' -> 'ㄹ' + 'ㅍ'
        15 => (8, 18), // 'ㅀ' -> 'ㄹ' + 'ㅎ'
        18 => (17, 9), // 'ㅄ' -> 'ㅂ' + 'ㅅ'
        _ => return None,
    })
}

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
        '\u{3180}' => '\u{1147}', // ㆀ (쌍이응)
        '\u{3181}' => '\u{114C}', // ㆁ (옛이응)
        '\u{3186}' => '\u{1159}', // ㆆ (여린히읗)
        _ => return None,
    })
}

pub fn compat_to_jungseong(ch: char) -> Option<char> {
    Some(match ch {
        'ㅏ'..='ㅣ' => char::from_u32(ch as u32 - 'ㅏ' as u32 + HANGUL_MODERN_JUNG_BASE)?,
        '\u{318D}' => '\u{119E}', // ㆍ (아래아)
        '\u{318E}' => '\u{11A1}', // ㆎ (아래아+ㅣ)
        _ => return None,
    })
}
