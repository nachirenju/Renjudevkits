//! Browser adapter; no native process or filesystem access.
use wasm_bindgen::prelude::*;
/// Pure analysis entry point. The browser facade runs this in a terminable Worker.
#[wasm_bindgen]
pub fn analyze_tactics(input: &str) -> String {
    renju_session::analyze_json(
        input,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
}
#[wasm_bindgen]
pub struct WasmSession {
    session: renju_session::Session,
}
#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            session: renju_session::Session::default(),
        }
    }
    pub fn command(&mut self, request: &str) -> String {
        self.session.execute_json(request)
    }
}
impl Default for WasmSession {
    fn default() -> Self {
        Self::new()
    }
}
