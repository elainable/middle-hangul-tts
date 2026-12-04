use crate::{
    hangul_common::{hangul_middle::HangulMiddle, is_hangul_modern, jong_split, jong_to_cho},
    hangul_tone::HangulTone,
};

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HangulSpeek {
    pub tone: HangulTone, // 방점 유무와 종류
    pub pitch: f32,       // 말하기 톤
    pub rate: f32,        // 말하기 속도
    pub spell: String,    // 표기 문자
    pub speek: char,      // 발음 문자
}

impl Default for HangulSpeek {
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

impl From<HangulTone> for HangulSpeek {
    fn from(tone: HangulTone) -> Self {
        let (pitch, rate) = tone.as_data();

        Self {
            tone,
            pitch,
            rate,
            spell: String::new(),
            speek: '\0',
        }
    }
}

impl HangulSpeek {
    pub fn link_prev(&mut self, prev: &mut Self) -> Result<(), String> {
        if !is_hangul_modern(prev.speek) || !is_hangul_modern(self.speek) {
            return Ok(());
        }

        let mut prev_middle = HangulMiddle::try_from(prev.speek)?;
        let mut curr_middle = HangulMiddle::try_from(self.speek)?;

        let Some(jong) = prev_middle.jong else {
            return Ok(());
        };

        if jong == 'ᆼ' || curr_middle.cho != 'ᄋ' {
            return Ok(());
        }

        let (remain, cho) = match jong_split(jong) {
            Some((remain, cho)) => (Some(remain), cho),
            None => (None, jong_to_cho(jong)?),
        };

        prev_middle.jong = remain;
        curr_middle.cho = cho;

        if let Some(modern) = prev_middle.to_modern() {
            prev.speek = modern.to_char();
        }
        if let Some(modern) = curr_middle.to_modern() {
            self.speek = modern.to_char();
        }

        Ok(())
    }
}
