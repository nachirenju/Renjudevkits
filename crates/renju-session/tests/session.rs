use renju_session::*;
use serde_json::{Value, json};
fn call(s: &mut Session, op: Value) -> Value {
    serde_json::from_str(&s.execute_json(&json!({"revision":null,"operation":op}).to_string()))
        .unwrap()
}
#[test]
fn transactions_and_sessions() {
    let mut a = Session::default();
    let mut b = Session::default();
    let first = call(&mut a, json!({"command":"play","at":[7,7]}));
    assert_eq!(first["snapshot"]["revision"], "1");
    assert_eq!(first["snapshot"]["cells"][112], 1);
    assert_eq!(
        call(&mut b, json!({"command":"getSnapshot"}))["snapshot"]["cells"][112],
        0
    );
    for op in [
        json!({"command":"play","at":[7,7]}),
        json!({"command":"play","at":[15,0]}),
        json!({"command":"setSetupStone","at":[0,0],"cell":1,"next":null}),
        json!({"command":"unknown"}),
    ] {
        let r = call(&mut a, op);
        assert_eq!(r["ok"], false);
        assert_eq!(r["snapshot"], first["snapshot"]);
    }
    let stale: Value =
        serde_json::from_str(&a.execute_json(r#"{"revision":"0","operation":{"command":"undo"}}"#))
            .unwrap();
    assert_eq!(stale["ok"], false);
    assert_eq!(
        call(&mut a, json!({"command":"undo"}))["snapshot"]["capabilities"]["redo"],
        true
    );
    assert_eq!(
        call(&mut a, json!({"command":"redo"}))["snapshot"]["capabilities"]["redo"],
        false
    );
}
#[test]
fn research_tree_and_overlays() {
    let mut s = Session::default();
    let sgf = "(;GM[4]SZ[15]AB[fg][hg][gf][gh]LB[aa:注]AR[aa:cc]XX[keep];B[gg]C[禁手解説])";
    let r = call(
        &mut s,
        json!({"command":"loadSgf","text":sgf,"legacy":false,"index":0}),
    );
    assert_eq!(r["ok"], true);
    assert_eq!(r["snapshot"]["markers"][0]["text"], "注");
    assert_eq!(r["snapshot"]["arrows"][0]["to"], json!([2, 2]));
    let selected = call(
        &mut s,
        json!({"command":"selectNode","node":"1","strict":false}),
    );
    assert_eq!(selected["ok"], true);
    assert!(
        !selected["snapshot"]["diagnostics"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        call(
            &mut s,
            json!({"command":"selectNode","node":"1","strict":true})
        )["ok"],
        false
    );
    assert_eq!(
        call(
            &mut s,
            json!({"command":"updateAnnotation","node":"1","patch":{"comment":"更新","extensions":{"future":true}}})
        )["ok"],
        true
    );
    let annotation = call(
        &mut s,
        json!({"command":"appendVariation","parent":"1","action":null}),
    );
    let id = annotation["snapshot"]["node_id"].as_str().unwrap();
    assert_eq!(
        call(&mut s, json!({"command":"removeVariation","node":id}))["snapshot"]["node_id"],
        "1"
    );
    let out = call(&mut s, json!({"command":"exportSgf","standard":false}));
    assert!(out["data"]["text"].as_str().unwrap().contains("XSDK"));
}
#[test]
fn geometry_is_core_geometry() {
    let g = geometry();
    for s in 0..8 {
        for i in 0..225 {
            let j = g["forward"][s][i].as_u64().unwrap() as usize;
            assert_eq!(g["inverse"][s][j], i);
        }
    }
}
#[test]
fn terminal_and_overlay_rejection() {
    let mut s = Session::default();
    for at in [
        [0, 0],
        [0, 1],
        [1, 0],
        [1, 1],
        [2, 0],
        [2, 1],
        [3, 0],
        [3, 1],
        [4, 0],
    ] {
        assert_eq!(call(&mut s, json!({"command":"play","at":at}))["ok"], true);
    }
    assert_eq!(
        call(&mut s, json!({"command":"getSnapshot"}))["snapshot"]["status"]["Win"]["winner"],
        "Black"
    );
    assert_eq!(
        call(&mut s, json!({"command":"inspectMove","at":[9,9]}))["data"]["legal"],
        false
    );
    call(
        &mut s,
        json!({"command":"createRecord","initial":null,"recordId":"r"}),
    );
    let before = call(&mut s, json!({"command":"getSnapshot"}));
    let invalid = call(
        &mut s,
        json!({"command":"updateAnnotation","node":"0","patch":{"extensions":{"sdkBoard":{"markers":[{"at":[99,0],"text":"bad","color":null}]}}}}),
    );
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["snapshot"], before["snapshot"]);
}
