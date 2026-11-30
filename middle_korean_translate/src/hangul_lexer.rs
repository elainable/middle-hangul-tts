use crate::{
    hangul_common::{
        compat_to_choseong, compat_to_jungseong, hangul_middle::HangulMiddle, is_choseong,
        is_compat_jamo, is_hangul_modern, is_jongseong, is_jungseong,
    },
    hangul_token::HangulToken,
    hangul_tone::HangulTone,
};

pub fn hangul_tokenize(input: &str) -> Result<Vec<HangulToken>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::<HangulToken>::new();

    while let Some(ch) = chars.next() {
        match ch {
            '\r' => continue,
            '\n' => {
                if !matches!(tokens.last(), None | Some(HangulToken::WaitLong)) {
                    tokens.push(HangulToken::WaitLong);
                }
            }
            ' ' => tokens.push(HangulToken::Wait),
            ',' => tokens.push(HangulToken::WaitLong),
            '.' => tokens.push(HangulToken::HangulTone(HangulTone::HIGH)),
            ':' => tokens.push(HangulToken::HangulTone(HangulTone::LONG)),
            ch if is_hangul_modern(ch) => {
                let mut hangul = HangulMiddle::try_from(ch)?;

                if hangul.jong.is_none()
                    && let Some(jong) = chars.next_if(|&c| is_jongseong(c))
                {
                    hangul.jong = Some(jong);
                }

                tokens.push(HangulToken::HangulMiddle(hangul));
            }
            ch if is_choseong(ch) || is_compat_jamo(ch) => {
                let cho = if is_choseong(ch) {
                    ch
                } else {
                    compat_to_choseong(ch).ok_or_else(|| {
                        format!("초성으로 쓸 수 없는 자모 '{}' 가 입력되었습니다", ch)
                    })?
                };

                let Some(jung) = chars
                    .next_if(|&c| is_jungseong(c) || compat_to_jungseong(c).is_some())
                    .map(|c| compat_to_jungseong(c).unwrap_or(c))
                else {
                    return Err(format!(
                        "중성을 예상하였지만 다른문자 '{}' 이 입력되었습니다",
                        chars.peek().unwrap_or(&'\0')
                    ));
                };

                let jong = chars.next_if(|&c| is_jongseong(c));

                tokens.push(HangulToken::HangulMiddle(HangulMiddle::new(
                    cho, jung, jong,
                )));
            }
            _ => {
                return Err(format!(
                    "중세국어 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                    ch
                ));
            }
        }
    }

    Ok(tokens)
}
