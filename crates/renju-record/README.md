# renju-record

棋譜・安定IDの変化ツリー・再生・byteベースの入出力。ファイルは直接変更しません。

自作コードはMITです。依存と検証データの条件は[監査](../../docs/LICENSE_AUDIT.md)を参照してください。LIB/DB、converter、GUI、engine、SQLiteはこのcrateに含めません。

```rust
use renju_record::*;
let p=Position::new(Board::empty(),Stone::Black,RuleSpec::Renju,PlayContext::FreePlay);
let mut r=GameRecord::new(RecordId("example".into()),p);
let root=r.tree().root();
let n=r.tree_mut().append(root,RecordAction::Move(Move{at:Coord::parse_label("H8")?,stone:Stone::Black}))?;
let a=r.tree_mut().append_annotation(n,NodeAnnotations{comment:"研究".into(),..Default::default()})?;
let view=r.replay(a,ReplayPolicy::StrictGame)?;
assert_eq!(view.history.len(),1);
let saved=write_json(&r)?;
assert_eq!(read_json(&saved)?,r);
# Ok::<(),Box<dyn std::error::Error>>(())
```

実行例: `cargo run -p renju-record --example edit --offline`。

## 公開API

| API | 使い分け・保証 |
|---|---|
| GameRecord::new / tree / tree_mut | RecordId、Metadata、初期Position、MoveTree、未知拡張を保持 |
| Metadata / OpeningInfo | 選手・大会・日時・結果、開局名・交換情報・5手目/10候補・選択結果。開局の合法性は判定しない |
| MoveTree::root / node / nodes | 読取専用RecordNodeのID、親、順序付きchildren、action、annotations、extensionsを取得 |
| append(parent, RecordAction) | 明示色Move、自由配置SetupDelta、保存用Pass。着手合法性とtree構造の妥当性は別 |
| append_annotation(parent, annotations) | 着手なしの注釈ノードを追加 |
| siblings / path / history | 兄弟、rootからのNodeId列、明示色の通常着手列。setup/annotation/passはhistoryに含めない |
| promote_mainline(node) | その親のchildren先頭へ移動。他の兄弟の相対順を保持 |
| remove_subtree(node) | 子孫のみ削除。root削除不可。残存ID不変、削除済みIDを再利用しない |
| annotate / edit_annotations / extensions_mut | 注釈全体の置換、closureでコメント・候補・評価・タグ・SGF注釈を編集、ノード拡張を編集 |
| TreeCursor::new / seek / current | 指定IDへ移動。seekは存在検査。削除済みcurrentを後で参照するとnode/replayはError |
| replay / GameRecord::replay | Phase 1のBoardEditor/Game/inspectを使用。ルールを再実装しない |
| write_json / read_json | version・座標規約・tree整合を検査。正常保存は全フィールドを保持 |
| write_sgf / read_sgf | SDK拡張を含むSGF。読込はcollection（Vec<GameRecord>）、書込は一局単位 |
| write_sgf_standard | 一般SGFだけを書出し。表現できない情報をExportReport.lossesで返す |
| read_legacy_viewer_sgf | 旧viewer/YixinGUIのGM[1]を明示的に救済。通常read_sgfはGM[1]を拒否 |
| RecordFormat / read_records | json、sgf、viewer-sgfを明示選択。LIB/DB等の推測・自動解釈をしない |

`RecordNode`の親子・ID・actionは外から変更できません。serdeによるMoveTree構築にも検証を適用し、存在しない親子、循環、到達不能ノード、重複ID、allocator不整合を拒否します。注釈の編集は局面を変えません。

Evaluationはengine、perspective、unit、JSON値、raw、depth/nodes/time、明示色PV、未知拡張を保持します。別engineの値を自動換算・比較しません。Candidateは座標・ラベル・評価群・拡張を持ちます。矢印やマーカー等の既存SGF注釈は `NodeAnnotations.sgf` にAR/LB/TR等のraw propertyとして保持し、描画用意味解析はPhase 3の課題です。

## 再生ポリシー

- **Structural**: 盤面へ適用し、手番違い・占有点への着手・禁手・終局後着手等を `ReplayIssue {node,message}` で診断します。占有点への明示色の置換も元着手を保持します。setupは通常着手数に含めず、指定時の手番を使います。
- **StrictGame**: 有効な初期PositionからcoreのGameを再生します。禁手、誤手番、重複着手、終局後着手、途中setup、passを拒否します。初期Positionに至る過去の履歴や開局規定を証明するものではありません。

どちらも元recordを変更しません。手番は石数から推測しません。同局面でも異なる枝・履歴のノードを統合しません。エラーは `RecordError`、不正入力で状態を半分変更しないAPIです。

## JSON v1

envelopeは `schemaVersion:1`、`coordinateSystem:"xy-top-left-0-14"`、`record`。Coordは検証付き `[x,y]`、Boardは225個の0/1/2、Stone/RuleSpecはRust enumの `Black`/`White`、`Renju`/`Freestyle`/`ExactFive` です。NodeIdと次ID counterは十進文字列で保存し、JS Numberの精度損失を避けます。

metadata、opening、node annotations、evaluation、candidate、record/node/treeの未知拡張字段は保持します。未知schema/未知action/未知envelope字段、coreの未知Position/Move字段は黙って落とさずError。旧アプリ固有JSONをSDK JSONと推測して読まないでください。

## SGFプロファイルと損失

標準はUTF-8、FF[4]、GM[4]、SZ[15]。B/W（明示色）、分岐・順序、C、AB/AW/AE、PL、PB/PW/EV/DT/RE/RU、矩形setup点、escaped bracket/backslash/改行継続を処理します。未知propertyはSGF raw mapに保持します。root setupはinitial Positionへ正規化し、元deltaをmetadata拡張 `sourceSgfRootSetup` にも保持します。

`write_sgf` は通常の木と初期配置を描いたSGFに、完全なSDK JSONを `XSDK` root propertyとして添えます。これによりID、注釈ノード、候補、評価、開局情報、未知拡張、allocatorをそのまま往復できます。取込時はXSDKから再生成した標準表現と実際のSGFを照合し、古いpayloadと編集済みの表現が矛盾すればError。勝手に片方を正本にしません。空白やproperty順序以外の変更が厳密比較で拒否される場合は、利用者が意図を確認してXSDKを除き標準SGFとして再取込します。

他のSGFソフトがXSDKを除去・無視した場合、SDK固有情報は保持されません。標準SGFだけが必要なら `write_sgf_standard` を使い、**必ずlossesを確認**してください。候補・評価・開局情報・未知JSON拡張・ID/allocator等が損失候補です。lossesを見ても保存を行うかは呼出側が決め、元ファイルを保持します。

標準SGFにはSDKの仮想rootを表すためのwrapperが追加されます。標準再取込ではIDや空注釈ノード数の一致は保証せず、手順・盤面・分岐・コメント・標準propertyの意味を保持します。IDを含めた完全往復にはJSONかXSDK付きSGFを使います。

SZ[15]とGM[4]を明示したファイルを対象にします。RUはRenju/Freestyle/ExactFive、情報保持用のTaraguchi-10表記に限定。RU省略時はこのRenju readerの既定Renjuを使用し、metadata拡張assumedLineRulesに仮定を記録します（元ファイルの規則が確定した意味ではない）。未知RU、非UTF-8 CA、15以外、root/game-infoが途中に現れる形式、同一ノードのmove+setup混在はError。passは保存・Structural再生のみ。未対応を合法と見なすことはありません。

入力/出力64MiB、tree 100,000ノード、SGF読込path 512ノード、出力pathはwrapper分を含めてそれ未満、出力の分岐nesting128を上限とします。範囲を超えるファイルはError。ブラウザ用buildや性能は今回未検証です。

## 異常系の扱い

```rust
use renju_record::*;
assert!(read_json(b"not JSON").is_err());
assert!(read_sgf("(;GM[4]SZ[19])").is_err());
assert!(RecordFormat::try_from("db").is_err());
```

Phase 3のrenju-sessionがrecordをRust側で保持し、cursorのreplayから盤面・手数・注釈DTOをUIに渡します。[接続API](../../docs/09-frontend-api.md)を参照。UIで禁手や手番を再実装せず、原本JSONを勝手に書き換えないでください。ReplayReportにgame_statusを追加し、既存decoderをdecode_sgf_pointとして公開しました。形式・ID・座標の互換性は維持します。

## 局面・問題・検索の追加API

`PositionPackage`、`Puzzle`、`PositionIndex`とversion付きcodecを追加。既存GameRecord、coreのルール・座標・対称処理を再利用します。[規格・API・制約](../../docs/13-portable-workspace-images.md)を参照してください。
