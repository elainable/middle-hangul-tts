use middle_korean_translate::{
    hangul_config::SpeekConfig, hangul_lexer::hangul_tokenize, hangul_parser::hangul_parse,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn parse(input: &str) -> Result<JsValue, JsError> {
    let tokens = hangul_tokenize(input).map_err(|e| JsError::new(&e))?;
    let result = hangul_parse(tokens, &SpeekConfig::default()).map_err(|e| JsError::new(&e))?;
    Ok(serde_wasm_bindgen::to_value(&result)?)
}
