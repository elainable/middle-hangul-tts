use crate::{
    hangul_config::SpeekConfig, hangul_speak::HangulSpeek, hangul_token::HangulToken,
    hangul_tone::HangulTone,
};

pub fn hangul_parse(
    tokens: Vec<HangulToken>,
    config: &SpeekConfig,
) -> Result<Vec<HangulSpeek>, String> {
    let mut results = Vec::<HangulSpeek>::new();
    let mut pending_tone: Option<HangulTone> = None;

    for token in tokens {
        match token {
            HangulToken::Wait => {
                results.push(HangulSpeek {
                    spell: " ".into(),
                    speek: ' ',
                    ..Default::default()
                });
            }
            HangulToken::WaitLong => {
                results.push(HangulSpeek {
                    spell: ",".into(),
                    speek: ',',
                    ..Default::default()
                });
            }
            HangulToken::HangulTone(tone) => pending_tone = Some(tone),
            HangulToken::HangulMiddle(middle) => {
                let tone = pending_tone.take().unwrap_or(HangulTone::LOW);
                let mut speek = HangulSpeek::from(tone);

                let modern = config.to_modern(&middle)?;

                speek.spell = middle.to_spell();
                speek.speek = modern.to_char();

                if config.sori_link
                    && let Some(prev) = results.last_mut()
                {
                    speek.link_prev(prev)?;
                }

                results.push(speek);
            }
        }
    }

    Ok(results)
}
