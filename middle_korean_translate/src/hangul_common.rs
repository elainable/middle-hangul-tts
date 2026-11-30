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

pub fn jong_to_cho(jong: char) -> Result<char, String> {
    Ok(match jong {
        'ᆨ' => 'ᄀ', // 'ㄱ' -> 'ㄱ'
        'ᆩ' => 'ᄁ', // 'ㄲ' -> 'ㄲ'
        'ᆫ' => 'ᄂ', // 'ㄴ' -> 'ㄴ'
        'ᆮ' => 'ᄃ', // 'ㄷ' -> 'ㄷ'
        'ᆯ' => 'ᄅ', // 'ㄹ' -> 'ㄹ'
        'ᆷ' => 'ᄆ', // 'ㅁ' -> 'ㅁ'
        'ᆸ' => 'ᄇ', // 'ㅂ' -> 'ㅂ'
        'ᆺ' => 'ᄉ', // 'ㅅ' -> 'ㅅ'
        'ᆻ' => 'ᄊ', // 'ㅆ' -> 'ㅆ'
        'ᆽ' => 'ᄌ', // 'ㅈ' -> 'ㅈ'
        'ᆾ' => 'ᄎ', // 'ㅊ' -> 'ㅊ'
        'ᆿ' => 'ᄏ', // 'ㅋ' -> 'ㅋ'
        'ᇀ' => 'ᄐ', // 'ㅌ' -> 'ㅌ'
        'ᇁ' => 'ᄑ', // 'ㅍ' -> 'ㅍ'
        'ᇂ' => 'ᄒ', // 'ㅎ' -> 'ㅎ'
        _ => {
            return Err(format!(
                "종성을 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                jong
            ));
        }
    })
}

pub fn jong_split(jong: char) -> Option<(char, char)> {
    Some(match jong {
        'ᆪ' => ('ᆨ', 'ᄉ'), // 'ㄳ' -> 'ㄱ' + 'ㅅ'
        'ᆬ' => ('ᆫ', 'ᄌ'), // 'ㄵ' -> 'ㄴ' + 'ㅈ'
        'ᆭ' => ('ᆫ', 'ᄒ'), // 'ㄶ' -> 'ㄴ' + 'ㅎ'
        'ᆰ' => ('ᆯ', 'ᄀ'), // 'ㄺ' -> 'ㄹ' + 'ㄱ'
        'ᆱ' => ('ᆯ', 'ᄆ'), // 'ㄻ' -> 'ㄹ' + 'ㅁ'
        'ᆲ' => ('ᆯ', 'ᄇ'), // 'ㄼ' -> 'ㄹ' + 'ㅂ'
        'ᆳ' => ('ᆯ', 'ᄉ'), // 'ㄽ' -> 'ㄹ' + 'ㅅ'
        'ᆴ' => ('ᆯ', 'ᄐ'), // 'ㄾ' -> 'ㄹ' + 'ㅌ'
        'ᆵ' => ('ᆯ', 'ᄑ'), // 'ㄿ' -> 'ㄹ' + 'ㅍ'
        'ᆶ' => ('ᆯ', 'ᄒ'), // 'ㅀ' -> 'ㄹ' + 'ㅎ'
        'ᆹ' => ('ᆸ', 'ᄉ'), // 'ㅄ' -> 'ㅂ' + 'ㅅ'
        _ => return None,
    })
}

pub fn compat_to_choseong(ch: char) -> Option<char> {
    Some(match ch {
        'ㄱ' => 'ᄀ',
        'ㄲ' => 'ᄁ',
        'ㄴ' => 'ᄂ',
        'ㄷ' => 'ᄃ',
        'ㄸ' => 'ᄄ',
        'ㄹ' => 'ᄅ',
        'ㅁ' => 'ᄆ',
        'ㅂ' => 'ᄇ',
        'ㅃ' => 'ᄈ',
        'ㅅ' => 'ᄉ',
        'ㅆ' => 'ᄊ',
        'ㅇ' => 'ᄋ',
        'ㅈ' => 'ᄌ',
        'ㅉ' => 'ᄍ',
        'ㅊ' => 'ᄎ',
        'ㅋ' => 'ᄏ',
        'ㅌ' => 'ᄐ',
        'ㅍ' => 'ᄑ',
        'ㅎ' => 'ᄒ',
        'ㅸ' => 'ᄫ', // ㅸ (가벼운비읍)
        'ㅿ' => 'ᅀ', // ㅿ (반치음)
        'ㆀ' => 'ᅇ', // ㆀ (쌍이응)
        'ㆁ' => 'ᅌ', // ㆁ (옛이응)
        'ㆆ' => 'ᅙ', // ㆆ (여린히읗)
        _ => return None,
    })
}

pub fn compat_to_jungseong(ch: char) -> Option<char> {
    Some(match ch {
        'ㅏ'..='ㅣ' => char::from_u32(ch as u32 - 'ㅏ' as u32 + HANGUL_MODERN_JUNG_BASE)?,
        'ㆍ' => 'ᆞ', // ㆍ (아래아)
        'ㆎ' => 'ᆡ', // ㆎ (아래아+ㅣ)
        _ => return None,
    })
}
