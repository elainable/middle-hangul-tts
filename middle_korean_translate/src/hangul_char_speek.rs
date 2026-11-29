use crate::hangul_config::SpeekConfig;

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum HangulTone {
    HIGH, // 높게 말하기 (.)
    LONG, // 길게 말하기 (:)
    LOW,  // 낮게 말하기 ( )
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HangulSpeekChar {
    pub tone: HangulTone, // 방점 유무와 종류
    pub pitch: f32,       // 말하기 톤
    pub rate: f32,        // 말하기 속도
    pub spell: String,    // 표기 문자 (원래 표기, 옛 자모는 조합형 자모 여러 개)
    pub speek: char,      // 발음 문자
}

impl Default for HangulSpeekChar {
    fn default() -> Self {
        Self {
            tone: HangulTone::LOW,
            pitch: 1.0,
            rate: 1.0,
            spell: String::new(),
            speek: '\0',
        }
    }
}

impl HangulSpeekChar {
    pub fn from_tone(tone: HangulTone, config: &SpeekConfig) -> Self {
        let data = config.tone_data(&tone);

        Self {
            tone,
            pitch: data.pitch,
            rate: data.rate,
            spell: String::new(),
            speek: '\0',
        }
    }
}
