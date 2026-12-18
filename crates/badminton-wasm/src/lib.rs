use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn tips_json(category: &str) -> String {
    badminton_core::tips_json(category)
}

#[wasm_bindgen]
pub fn match_status(score_a: u32, score_b: u32) -> String {
    badminton_core::match_status(score_a, score_b).to_string()
}

#[wasm_bindgen]
pub fn address() -> String {
    badminton_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn plus_code() -> String {
    badminton_core::PLUS_CODE.to_string()
}
