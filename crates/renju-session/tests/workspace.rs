use renju_session::Session;

#[test]
fn text_import_and_sgf_mainline() {
    let mut s = Session::default();
    let r = call(&mut s, json!({"command":"loadNotation","text":"h8 I9,j10"}));
    assert_eq!(r["snapshot"]["last_move"], json!([9, 5]));
    let r = call(&mut s, json!({"command":"undo"}));
    assert_eq!(r["snapshot"]["last_move"], json!([8, 6]));
    let text = "(;GM[4]SZ[15];B[hh](;W[ig];B[jf])(;W[hi]))";
    let r = call(
        &mut s,
        json!({"command":"loadSgf","text":text,"legacy":false,"index":0}),
    );
    assert_eq!(r["snapshot"]["move_numbers"], json!([]));
    let r = call(
        &mut s,
        json!({"command":"loadSgf","text":text,"legacy":false,"index":0,"mainlineEnd":true}),
    );
    assert_eq!(r["snapshot"]["last_move"], json!([9, 5]));
    let tree = call(&mut s, json!({"command":"getRecordTree"}));
    assert_eq!(
        tree["data"]["tree"]["nodes"]["1"]["children"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
use serde_json::{Value, json};
fn call(s: &mut Session, operation: Value) -> Value {
    let r: Value = serde_json::from_str(
        &s.execute_json(&json!({"revision":null,"operation":operation}).to_string()),
    )
    .unwrap();
    assert_eq!(r["ok"], true, "{r}");
    r
}
#[test]
fn editing_is_separate_from_navigation_and_ids_never_reuse() {
    let mut s = Session::default();
    call(
        &mut s,
        json!({"command":"createRecord","initial":null,"recordId":"r"}),
    );
    let a = call(&mut s, json!({"command":"play","at":[1,3]}))["snapshot"]["node_id"].clone();
    call(
        &mut s,
        json!({"command":"updateAnnotation","node":a,"patch":{"comment":"new"}}),
    );
    let undone = call(&mut s, json!({"command":"editUndo"}));
    assert_eq!(undone["snapshot"]["annotations"]["comment"], "");
    assert_eq!(undone["snapshot"]["node_id"], a);
    call(&mut s, json!({"command":"editRedo"}));
    assert_eq!(
        call(&mut s, json!({"command":"getSnapshot"}))["snapshot"]["annotations"]["comment"],
        "new"
    );
    call(&mut s, json!({"command":"editUndo"}));
    call(&mut s, json!({"command":"editUndo"}));
    let b = call(&mut s, json!({"command":"play","at":[4,6]}))["snapshot"]["node_id"].clone();
    assert_ne!(a, b);
    assert_eq!(
        call(&mut s, json!({"command":"getEditingState"}))["data"]["canRedo"],
        false
    );
}
#[test]
fn workspace_restores_game_redo_and_record_cursor_unknown_data() {
    let mut s = Session::default();
    call(&mut s, json!({"command":"play","at":[1,3]}));
    call(&mut s, json!({"command":"play","at":[2,5]}));
    call(&mut s, json!({"command":"undo"}));
    let text = call(&mut s, json!({"command":"captureDocument"}))["data"]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut raw: Value = serde_json::from_str(&text).unwrap();
    raw["futureExtension"] = json!({"keep":true});
    let mut restored = Session::default();
    let r = call(
        &mut restored,
        json!({"command":"restoreDocument","text":raw.to_string()}),
    );
    assert_eq!(r["snapshot"]["mode"], "game");
    assert_eq!(r["snapshot"]["capabilities"]["redo"], true);
    assert_eq!(
        call(&mut restored, json!({"command":"getEditingState"}))["data"]["dirty"],
        false
    );
    let exported = call(&mut restored, json!({"command":"captureDocument"}));
    let raw: Value = serde_json::from_str(exported["data"]["text"].as_str().unwrap()).unwrap();
    assert_eq!(raw["futureExtension"]["keep"], true);
    call(&mut restored, json!({"command":"redo"}));
    call(
        &mut restored,
        json!({"command":"convertToRecord","recordId":"r"}),
    );
    let document = call(&mut restored, json!({"command":"captureDocument"}));
    let expected = call(&mut restored, json!({"command":"getSnapshot"}));
    call(
        &mut s,
        json!({"command":"restoreDocument","text":document["data"]["text"]}),
    );
    assert_eq!(
        call(&mut s, json!({"command":"getSnapshot"}))["snapshot"]["node_id"],
        expected["snapshot"]["node_id"]
    );
}
#[test]
fn package_transfer_keeps_numbers_and_unknown_fields_without_fake_history() {
    let mut s = Session::default();
    call(&mut s, json!({"command":"play","at":[1,3]}));
    let package = call(&mut s, json!({"command":"exportPosition","orientation":6}));
    let mut data: Value = serde_json::from_str(package["data"]["text"].as_str().unwrap()).unwrap();
    data["unknown"] = json!(123);
    let mut b = Session::default();
    let r = call(
        &mut b,
        json!({"command":"importPosition","text":data.to_string(),"recordId":"copy"}),
    );
    assert_eq!(r["snapshot"]["move_numbers"][0]["number"], 1);
    assert_eq!(r["snapshot"]["capabilities"]["undo"], false);
    let exported = call(&mut b, json!({"command":"exportPosition","orientation":6}));
    let value: Value = serde_json::from_str(exported["data"]["text"].as_str().unwrap()).unwrap();
    assert_eq!(value["unknown"], 123);
    assert_eq!(value["moveNumbers"], data["moveNumbers"]);
    // A reserved extension inside an otherwise valid record is untrusted too.
    let exported = call(&mut b, json!({"command":"exportJson"}));
    let mut corrupt: Value =
        serde_json::from_str(exported["data"]["text"].as_str().unwrap()).unwrap();
    corrupt["record"]["sdkPositionPackage"]["moveNumbers"][0]["at"] = json!([0, 0]);
    let loaded = call(
        &mut b,
        json!({"command":"loadJson","text":corrupt.to_string()}),
    );
    assert_eq!(loaded["snapshot"]["move_numbers"], json!([]));
    let preserved = call(&mut b, json!({"command":"exportJson"}));
    let preserved: Value =
        serde_json::from_str(preserved["data"]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        preserved["record"]["sdkPositionPackage"]["moveNumbers"][0]["at"],
        json!([0, 0])
    );
}
