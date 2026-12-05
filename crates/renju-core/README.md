# renju-core 0.1.0

Phase 1のRust APIです。既定ビルドの通常依存はありません。Phase 2用のoptional `serde` featureを追加しました。Coordは検証付きxy tuple、Boardは検証付き225要素配列として変換します。Position/Moveの未知字段は黙って捨てず拒否します。既存のルール処理・API動作は変更していません。React/TypeScript/WASM/Tauriの接続はPhase 3で追加します。今のAPIをJavaScriptから直接呼べるとはしていません。

```rust
use renju_core::*;
let initial = Position::new(Board::empty(), Stone::Black,
    RuleSpec::Renju, PlayContext::FreePlay);
let mut game = Game::from_position(initial)?;
game.play(Coord::parse_label("H8")?)?;
assert_eq!(game.play(Coord::parse_label("H8")?), Err(Error::Occupied));
let key = canonicalize(game.position()).key;
game.undo();
game.redo();
# Ok::<(), Error>(())
```

他アプリでは `[dependencies] renju-core = { path = ".../crates/renju-core" }` を使用できます。リモート作成後はprivate repositoryの特定tag/commitへ固定してください。まだ公開remote/tagは作成していません。

## APIの責務

| 型・関数 | 仕様 |
|---|---|
| Coord::new/from_index/parse_label | 全入口で範囲検査。左上(0,0)、A15、index=y*15+x。ASCIIラベルのみ。空白除去は呼出側 |
| Board::empty/try_from_cells/get/cells | 225交点。0=空、1=黒、2=白。読取専用。入力の不正値・長さを拒否 |
| BoardEditor::set/remove/snapshot/into_position | 研究用の任意配置。手番や石数を推測せず、Position化で明示 |
| Position::new/board/side_to_move/rules/context | 任意配置と明示的な次手番・石の規則。構築は失敗しない（各入力型が有効） |
| Position::forbidden/forbidden_points | 空点に黒を置いた場合の判定。白手番でも研究用に使用可。占有点はError。非連珠では禁手なし |
| Position::inspect | 現手番の局所的な着手検査。元盤面不変。過去の終局はGameが管理 |
| Game::from_position/play/status/moves | 初期五連・黒長連は拒否。full boardは引分け。禁手は拒否、失敗時不変。終局後play拒否 |
| Game::undo/redo | setup石を残して盤面・手番・終局を復元。新規着手でRedo破棄 |
| Symmetry::ALL/apply/inverse/then/board | viewer T0..T7。thenはnext(self(point))。黒白交換なし |
| exact_key / ExactKey | 方向固定、完全配置・手番・rule・FreePlay文脈で等値判定。HashMapに利用可 |
| canonicalize / CanonicalKey | 2bit packの辞書順最小、同値は最小T番号。旧乱数に非依存。返すpositionは正規化方向 |
| legacy_viewer_hash | viewerのLCG加数1・8方向minのu64。互換比較専用で完全等値判定に使わない |

coreのキー構造はprivateで、Eq/Hashを使うメモリキーです。保存用codecはrenju-recordの`position_key`／`position_from_key`（rpos1）へ追加しました。[仕様](../../docs/13-portable-workspace-images.md)を参照。旧ハッシュやcoreのDebug出力を保存用codecとして扱いません。

旧API案からの差: Position::new/BoardEditor::into_positionは有効型のみ受け取り直接Positionを返します。Board::cellsはFFIと判定再利用に適した読取専用u8配列です。RuleSpecは固定された3つのversion 1規則です。新SDKに既存公開利用者はなく、既存アプリのAPI・保存形式は変更していません。

## 規則・未対応

Renjuは黒exact fiveを優先、白は5以上。Freestyleは両色5以上、ExactFiveは両色ちょうど5。既に別所にある五連で新しい禁手を免除しません。勝ち・三の延長の条件は[RIF §3/9](https://www.renju.net/rifrules/)を根拠にしています。

Gameは禁手拒否の操作モデル。エンジンの禁手を反則負けとして記録する場合は、上位の対局管理がinspectのError::Forbiddenを裁定し、返された不正着手も別イベントとして保存してください。Gameへ不正着手を強制挿入するAPIはありません。

詳細ForbiddenAnalysis（複数理由、三・四の方向、形状証拠）は未実装。現行高速判定の単一理由から詳細情報を推測しません。タラグチ10、パス、交換、候補提示、申告・時計による裁定も未対応です。

将来のrenju-openingは独立したOpeningStateとOpeningAction（交換・候補提示/選択）およびplayer/color対応を保持し、通常のMove/Stoneと区別します。coreは石の規則を担当し、開局中はOpeningStateが操作を検査します。開局状態全体のキーは上位でcoreキーと結合し、FreePlayキーだけで開局状態を同一視しません。

候補手統計も未実装。将来は「個々の交点を保持」と「盤面のstabilizer下の候補orbitを統合」の明示policyを用意します。現時点のto_canonicalは決定的な一つの向きで、統計の自動合算を意味しません。

Phase 2で棋譜tree・注釈・JSON／SGF、Phase 3でUI・WASM／Tauri接続を追加済み。[公開APIと導入](../../docs/09-frontend-api.md)を参照。coreのGameにはredo可否を取得するcan_redo()を追加し、MoveEffectはserde feature時に転送可能です。engineとSQLiteは後続です。
