//! Synthetic, SDK-generated research fixture; evaluation is illustrative, not engine output.
use renju_record::*;
use serde_json::json;
fn main() {
    let mut r = GameRecord::new(
        RecordId("sdk-demo".into()),
        Position::new(
            Board::empty(),
            Stone::Black,
            RuleSpec::Renju,
            PlayContext::FreePlay,
        ),
    );
    r.metadata.black = Some("研究用サンプル".into());
    r.metadata.opening.name = Some("タラグチ10（情報保存例・進行判定なし）".into());
    r.metadata.opening.ten_candidates = vec![Coord::new(6, 6).unwrap(), Coord::new(8, 8).unwrap()];
    r.metadata
        .extensions
        .insert("exampleOnly".into(), json!(true));
    let root = r.tree().root();
    r.tree_mut().edit_annotations(root,|a|{
        a.comment="SDK生成の研究例。評価は表示確認用の架空値です。分岐を選択すると盤面が変わります。".into();
        a.candidates.push(Candidate{at:Coord::new(7,7).unwrap(),label:Some("A".into()),evaluations:vec![Evaluation{engine:"表示サンプル（解析なし）".into(),perspective:Some(Stone::Black),unit:"score".into(),value:json!(120),raw:Some("+120".into()),depth:Some(12),..Default::default()}],extensions:Extensions::new()});
        a.extensions.insert("sdkBoard".into(),json!({"markers":[{"at":[5,5],"text":"注","color":null}],"arrows":[{"from":[5,5],"to":[7,7],"color":null}]}));
    }).unwrap();
    let first = r
        .tree_mut()
        .append(
            root,
            RecordAction::Move(Move {
                at: Coord::new(7, 7).unwrap(),
                stone: Stone::Black,
            }),
        )
        .unwrap();
    r.tree_mut()
        .append(
            first,
            RecordAction::Move(Move {
                at: Coord::new(7, 8).unwrap(),
                stone: Stone::White,
            }),
        )
        .unwrap();
    r.tree_mut()
        .append(
            first,
            RecordAction::Move(Move {
                at: Coord::new(8, 7).unwrap(),
                stone: Stone::White,
            }),
        )
        .unwrap();
    println!("{}", String::from_utf8(write_json(&r).unwrap()).unwrap());
}
