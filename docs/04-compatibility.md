# 互換性と移行計画

2026-11-17追加のrpos1局面キー、局面パッケージ、問題・作業保存は[共通データ規格](13-portable-workspace-images.md)を参照。旧ハッシュ・既存SDK JSON／SGFを上書き・自動変換するものではありません。

これは将来の移行手順案です。既存ファイル・SQLite・アプリコードには今回変更を加えていません。

## 1. 座標の対照表

SDKはviewerに合わせ **左上原点・x右・y下・0..14・index=y*15+x**。

| 同じ盤上の交点 | viewer/SDK内部 | viewer表示 | SGF point | anki/databaseの座標ラベル系内部 |
|---|---|---|---|---|
| 左上 | (0,0) | A15 / a15 | aa | (0,14) |
| 左下 | (0,14) | A1 / a1 | ao | (0,0) |
| 中央 | (7,7) | H8 / h8 | hh | (7,7) |
| 右上 | (14,0) | O15 / o15 | oa | (14,14) |

anki/databaseの `(x,y)` を同じラベル・物理位置のSDK座標へ変換する場合は `(x,14-y)`。Yixinの通常数値BOARDはviewerと同じxyを使います。engineの文字PVは別profileで変換します。

中央H8だけでは上下反転の不具合を発見できません。四隅、A2、C11、O14を必須fixtureにします。過去のデータにcoordinateSystemの宣言がない場合、保存元schema/profileで規約を決め、手番や石数で推測しません。

## 2. 8対称の番号

viewerでの式（x,yとも0..14）:

| viewer/SDK番号 | 変換後(x,y) | 同じ数値座標上でのYixin positions / anki transform番号 |
|---|---|---|
| T0 | (x,y) | 0 |
| T1 | (y,14-x) | 3 |
| T2 | (14-x,14-y) | 2 |
| T3 | (14-y,x) | 1 |
| T4 | (x,14-y) | 6 |
| T5 | (y,x) | 7 |
| T6 | (14-x,y) | 4 |
| T7 | (14-y,14-x) | 5 |

この表は同じ数値のxyに対する関数比較です。**上下の座標基底を同時に変える移行では、この番号表だけをそのまま使用しません。**

保存候補がcanonical座標の場合の安全な移行順:

1. 保存元の旧規約と旧to_canonicalを特定する。
2. 旧inverseで元の盤面座標へ戻す。
3. 必要な座標系変換（例: y反転）を適用する。
4. SDKで元盤面を再構築し、新しいto_canonicalで再正規化する。
5. 元方向へ戻した候補・PV・矢印・ラベルが移行前と同じ物理交点を示すことを確認する。

旧方向が保存されていないhashのみから向きを復元しません。候補の向きが曖昧なデータは保留として表示し、勝手に回転させないでください。

## 3. 現存キーと併存

| 既存方式 | 内容 | 移行方針 |
|---|---|---|
| viewer canonical u64 | LCG加数1の8方向min hash | `LegacyViewerHashV1` として維持、等値判定の唯一の材料にしない |
| viewer DBファイルの座標key | 黒白座標とheader、辞書順の向き | 形式固有codecを維持。SDKメモリkeyに置換して書き出さない |
| database core | 加数1442695040888963407、hash/move_count/side | `LegacyDatabaseHashV1` として名前を分ける。SDK表で再index |
| database解析 | decimal `hash:move_count:b/w` | 元手順から再構築し旧/新key対応表を作る。engine/root/候補方向も検証 |
| database開局登録 | `Bxx,yy|Wxx,yy...` の8方向最小文字列 | 黒白・座標規約をadapterで読み、元値を残す |
| Yixin positions | `[u64;8]` の2bit完全配置最小配列 | 変換番号・数値配列比較規約が異なる。元手順から新keyを生成 |
| anki | explicit matching_symmetry・route共有 | route IDとedgeを保持し、局面一致でrouteを自動統合しない |

新key導入の移行は **旧字段を残して新indexを追加→二重照合→新検索へ切替**。旧hashからnew keyを単純算術変換しません。実盤面か元棋譜が必要です。衝突・不足情報・未知ruleは対応表の例外リストに残します。

## 4. 形式別の互換性

| 形式 | 現在の基準実装 | SDKの方針・注意 |
|---|---|---|
| RenLib .lib | viewer read/write、木・comment・label、encoding_rs | 優先的に抽出。root/pass sentinel、削除ノード、文字encoding、16bit text上限、大きいファイルをfixture化 |
| Yixin系 .db | viewer read/write、plain/LZ4入力、UTF-8 metadata、BTXT | まずread。再構成履歴を原本と区別。exportは同局面マージ・注釈衝突・評価丸めをlossとして示す |
| 座標文字列 | viewer h8等、15-yの行 | `ViewerNotation` profile。寛容parseからstrict parseへ変える際は読み飛ばした位置を診断 |
| SGF旧viewer | GM[1]、単純着手列 | `LegacyViewerSgf` 明示profileで救済。変化を直列化する旧parserを汎用readerには使わない |
| SGF標準 | SDKでは未実装 | GM[4]、FF[4]、UTF-8。色・変化・comment・setup等を保持するtree codecを用意 |
| Yixin独自XML | schemaVersion=1、renjuGames、評価、SGF paths | 別adapter。RIF XMLと同じparserにしない |
| RenjuNet .rif XML | database `rif_xml.rs` | 元ID・大会・選手・結果・rule情報を保存。SDKの座標へ変換。MVP後 |
| PSQ/PGN | database importモジュール | 拡張子だけで方言が同じとせず、既存入力fixtureを確認して段階追加 |
| Yixin履歴JSON | SavedGame schema、時計・設定等を含む | 共通部分を変換、アプリ字段をextensionsへ。元resultを再判定で上書きしない |
| anki JSON | deck/route/回答・カテゴリ・練習結果等 | 棋譜/注釈をadapterで抽出。学習データはアプリ固有として保持 |
| SDK JSON | 新設のversion付きschema | 完全な棋譜・root・変化・注釈の正本。既存JSON形式をこのschemaとして解釈しない |

標準SGFのGM[4]とviewer旧出力のGM[1]は区別が必要です。SGFのsetup/annotationを扱えることと通常着手の合法性は別に検証します。[SGF一次仕様](https://www.red-bean.com/sgf/properties.html)

UTF-8へ変換できても、旧encodingへ再出力できない文字がある場合はreplacementを黙って書き込みません。未編集データのraw property/文字列byte保存、または変換不能errorを形式ごとに決めます。全形式でbyte同一の再保存を保証する案ではなく、意味的保存と未知字段の損失報告を基準とします。

## 5. 禁手結果の互換性

viewerの基準動作を回帰fixtureに残し、既知のcase225/245等の修正を明示します。保存済みの勝敗・評価・コメントは再計算で変更しません。修正前のengine評価を新しい合法性が確認済みの結果として表示しません。

必要に応じて読み取り専用の `LegacyViewer` 判定profileを検証・比較用に用意できますが、二つの規則実装を新規アプリの標準として恒久維持することは推奨しません。標準は根拠を示した修正版とし、互換比較用コードはaudit/test側へ限定するのが第一案です。

## 6. 既存アプリごとの接続順

| アプリ | 置換単位 | 残すアプリ責務 |
|---|---|---|
| viewer | core座標/board/forbidden、旧hash互換adapter、次にformats/tree | egui、設定、ファイルUI、GIF/画像、VCF/VCT起動、platform lifecycle |
| YixinGUI | engine transport/parser/command、盤面snapshot DTO | 時計・大会・配信・対局裁定・履歴画面・独自サービス |
| ankirenju | core/WASM呼出、盤面rendererのadapter | deck/route/学習結果・カテゴリ・既存SQLite schema |
| database | 座標/key adapter、indexコア。まずside-by-side検索 | 選手・大会・rating・WHR等の統計、既存フィルタとreports |

viewerのsolverが配置済み禁手入口を使うため、core変更の影響をsolver回帰でも確認します。ソルバー本体のSDK移植とは切り離して作業します。

## 7. データ移行の手順案

1. 対象アプリ・対象バージョン・移行対象ファイルを固定し、バックアップとSHA-256を作成する。
2. 旧readerでsource schemaを確定し、新readerはread-onlyで同じデータを並行読込する。
3. 全ノード/枝/コメント/候補/結果/元IDと、代表局面の向き・手番・ルールを照合する。
4. 別DB/別ファイルへ書き出す。SQLite schema migrationとindex構築はtransactionと版番号を使い、既存DBを初回から直接変換しない。
5. 全件数・再読込・代表query・候補方向・loss reportを確認する。結果を人が確認するまで旧データを残す。
6. アプリの読込経路を新形式/SDKへ切り替える。切戻し方法を残し、旧字段は後続リリースまで保持する。

上書き保存のatomic renameやbackup運用はnative I/Oレイヤーの責務。WASMではブラウザのdownload/storage adapterが担当します。新SDKのtree操作が既存学習DBのrouteを勝手にcascade deleteすることはありません。

## 8. Phase 3の接続手順

React／WASM／Tauriへの導入、座標の境界、Gameから研究棋譜への変換は[フロントエンドAPIと移行](09-frontend-api.md)を参照。今回も既存アプリ・元ファイルの変更は行っていません。
