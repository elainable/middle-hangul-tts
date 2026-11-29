use crate::{
    hangul_char::HangulChar,
    hangul_char_speek::{HangulSpeekChar, HangulTone},
    hangul_config::SpeekConfig,
    hangul_tokenize::HangulToken,
};

pub fn hangul_parse(
    tokens: Vec<HangulToken>,
    config: &SpeekConfig,
) -> Result<Vec<HangulSpeekChar>, String> {
    let mut results = Vec::<HangulSpeekChar>::new();
    let mut pending_tone: Option<HangulTone> = None;

    for token in tokens {
        match token {
            HangulToken::WaitShort => {
                results.push(HangulSpeekChar {
                    spell: " ".into(),
                    speek: ' ',
                    ..Default::default()
                });
            }
            HangulToken::WaitLong => {
                results.push(HangulSpeekChar {
                    spell: ",".into(),
                    speek: ',',
                    ..Default::default()
                });
            }
            HangulToken::ToneHigh => {
                pending_tone = Some(HangulTone::HIGH);
            }
            HangulToken::ToneLong => {
                pending_tone = Some(HangulTone::LONG);
            }
            HangulToken::Hangul(jamo) => {
                let tone = pending_tone.take().unwrap_or(HangulTone::LOW);
                let mut speek_char = HangulSpeekChar::from_tone(tone, config);
                let mut curr_char = config.to_modern(&jamo)?;

                speek_char.spell = jamo.to_spell();

                if config.sori_link
                    && let Some(prev_speek) = results.last_mut()
                    && prev_speek.speek != ' '
                    && prev_speek.speek != ','
                {
                    let mut prev_char = HangulChar::from_char(prev_speek.speek)?;
                    prev_char.sori_link(&mut curr_char)?;
                    prev_speek.speek = prev_char.to_char();
                }

                speek_char.speek = curr_char.to_char();
                results.push(speek_char);
            }
        }
    }

    Ok(results)
}
