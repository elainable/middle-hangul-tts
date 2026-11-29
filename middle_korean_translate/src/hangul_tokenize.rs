use crate::{
    hangul_char::{
        HANGUL_BASE, HANGUL_CHOSEONG_BASE, HANGUL_CHOSEONG_END, HANGUL_COMPAT_JAMO_BASE,
        HANGUL_COMPAT_JAMO_END, HANGUL_END, HANGUL_JONGSEONG_BASE, HANGUL_JONGSEONG_END,
        HANGUL_JUNGSEONG_BASE, HANGUL_JUNGSEONG_END,
    },
    hangul_jamo::{HangulJamo, compat_to_choseong},
};

#[derive(Debug)]
pub enum HangulToken {
    ToneHigh,
    ToneLong,
    WaitShort,
    WaitLong,
    /// 원래 자모 그대로의 음절입니다 (현대한글로 바꾸는 건 parse 에서 설정을 보고 합니다)
    Hangul(HangulJamo),
}

fn is_jung(c: char) -> bool {
    (HANGUL_JUNGSEONG_BASE..=HANGUL_JUNGSEONG_END).contains(&(c as u32))
}

fn is_jong(c: char) -> bool {
    (HANGUL_JONGSEONG_BASE..=HANGUL_JONGSEONG_END).contains(&(c as u32))
}

pub fn hangul_tokenize(input: &str) -> Result<Vec<HangulToken>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::<HangulToken>::new();

    while let Some(ch) = chars.next() {
        match ch {
            '\n' | '\r' => continue,
            ' ' => tokens.push(HangulToken::WaitShort),
            ',' => tokens.push(HangulToken::WaitLong),
            '.' => tokens.push(HangulToken::ToneHigh),
            ':' => tokens.push(HangulToken::ToneLong),
            _ => match ch as u32 {
                HANGUL_BASE..=HANGUL_END => {
                    let mut jamo = HangulJamo::from_syllable(ch)?;
                    // 받침 없는 완성형 뒤에 조합형 종성이 붙은 경우 (듀 + ᇰ)
                    if jamo.jong.is_none()
                        && let Some(jong) = chars.next_if(|&c| is_jong(c))
                    {
                        jamo.jong = Some(jong);
                    }
                    tokens.push(HangulToken::Hangul(jamo));
                }
                HANGUL_CHOSEONG_BASE..=HANGUL_CHOSEONG_END
                | HANGUL_COMPAT_JAMO_BASE..=HANGUL_COMPAT_JAMO_END => {
                    let cho = if (HANGUL_CHOSEONG_BASE..=HANGUL_CHOSEONG_END).contains(&(ch as u32))
                    {
                        ch
                    } else {
                        compat_to_choseong(ch).ok_or_else(|| {
                            format!("초성으로 쓸 수 없는 자모 '{}' 가 입력되었습니다", ch)
                        })?
                    };
                    let Some(jung) = chars.next_if(|&c| is_jung(c)) else {
                        return Err(format!(
                            "중성을 예상하였지만 다른문자 '{}' 이 입력되었습니다",
                            chars.peek().unwrap_or(&'\0')
                        ));
                    };
                    let jong = chars.next_if(|&c| is_jong(c));

                    tokens.push(HangulToken::Hangul(HangulJamo::new(cho, jung, jong)));
                }
                _ => {
                    return Err(format!(
                        "중세국어 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                        ch
                    ));
                }
            },
        }
    }

    Ok(tokens)
}
