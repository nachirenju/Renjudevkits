use super::*;
use serde_json::{Value, json};
use std::ffi::CStr;

unsafe fn decode(result: *mut c_char) -> Value {
    assert!(!result.is_null());
    let value = serde_json::from_slice(unsafe { CStr::from_ptr(result) }.to_bytes());
    unsafe { renju_string_free(result) };
    value.unwrap()
}

unsafe fn command(session: *mut RenjuSession, operation: Value) -> Value {
    let input = json!({"revision":null,"operation":operation}).to_string();
    unsafe {
        decode(renju_session_command(
            session,
            input.as_ptr().cast(),
            input.len(),
        ))
    }
}

#[test]
fn session_and_analysis_use_the_shared_contract() {
    assert_eq!(renju_abi_version(), 1);
    let first = renju_session_new();
    let second = renju_session_new();
    unsafe {
        let loaded = command(first, json!({"command":"loadNotation","text":"h8i9j10"}));
        assert_eq!(loaded["ok"], true);
        assert_eq!(loaded["snapshot"]["cells"][112], 1);
        let occupied = command(first, json!({"command":"play","at":[7,7]}));
        assert_eq!(occupied["ok"], false);
        assert_eq!(
            command(second, json!({"command":"getSnapshot"}))["snapshot"]["cells"][112],
            0
        );
        let snapshot = &loaded["snapshot"];
        let request = json!({
            "revision":snapshot["revision"], "position":snapshot["position"],
            "kind":"vcf", "options":{}
        })
        .to_string();
        let result = decode(renju_analyze(request.as_ptr().cast(), request.len()));
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(result["report"]["revision"], snapshot["revision"]);
        assert!(renju_session_command(first, ptr::null(), 1).is_null());
        assert!(renju_session_command(first, [0xff_u8].as_ptr().cast(), 1).is_null());
        renju_session_free(first);
        renju_session_free(second);
    }
}
