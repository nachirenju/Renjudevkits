# 既存コードの調査結果

調査日: 2026-11-13。以下はローカルの現在のファイルに対する結果です。READMEの記述と実装が違う場合は実装を優先しました。

## 1. 対象と確認の深さ

| 対象 | 所在 | 確認範囲 |
|---|---|---|
| **基準: renju_viewer** | `rust_renjulibviewer\renju_viewer` | manifest、盤面、履歴、禁手、8対称、ノード、パーサー、ライター、描画、主要呼出元、既存テスト、ライセンス |
| **エンジン基準: YixinGUI** | `YixinGUI` | Rust起動・出力解析、設定、対局・研究コマンド生成、状態管理、React盤面、棋譜入出力、record-viewer-core、テスト |
| 暗記カード | `ankirenju` | 独立Rust core、禁手ラッパー、WASM境界、React盤面、SQLiteの構造、README、テスト |
| 棋譜データベース・研究 | `renjudarabase` | core/import/index、座標・8対称・キー、開局登録・解析キー、永続化の参照箇所 |
| 旧Webビューア | `renjulibviewer` | manifest、README、main.jsの盤面・ノード・ハッシュ構造を補助確認 |
| 対局・内蔵探索アプリ | `renjugame\renju-studio` | manifest、TS core、Rust探索内の禁手実装、テストファイル群を補助確認 |

後二者は全機能・全テストを監査していません。ディスク上の連珠関連フォルダをすべて調査済みとはしていません。研究アプリ配下の `renju-note-main` / `renjukit-ts-main` は同梱参照物の存在だけを確認しており、採用根拠には使用しません。

指定された二つのフォルダはどちらも読み取れました。必要パスが不明で推測した実装はありません。各フォルダで `AGENTS.md` は検出されませんでした。

GitのHEAD参照を直接読み取った値:

| 対象 | HEAD参照のコミット |
|---|---|
| viewer | `34f93292c10842892e03f273166fe8f4f1d2d36d` |
| YixinGUI | `51ed06bdc153924a892e0047952f6de98be28eac` |
| ankirenju | `4d9c42fe171b4f7fff8cfc06070c9bff0103ef40` |
| renjudarabase | `02ff1aaa01598f0f135a34301eb4afdaaa6b29ba` |

外部フォルダでの `git -C ... status` は実行環境によりPermission deniedとなったため、これらを「未変更のコミット内容そのもの」とは断定しません。実際に検証したファイルは [SHA-256記録](../audit/source-fingerprints.json) で区別します。

## 2. 基準プロジェクト renju_viewer

### 構成・技術

Rust edition 2024、eframe/egui 0.30。native、WASM、Android、iOSの条件分岐があります。`src/main.rs` がアプリ状態・ファイル選択・探索・木編集を持ち、独立した再利用用crateの境界にはなっていません。

```text
src/board.rs              表示盤面・初期配置・着手履歴
src/core/{node,hash_board,zobrist}.rs
                         24バイトノード・テキストプール・検索用盤面・8対称
src/io/{parser,writer}.rs RenLibとYixin系DB
src/exportkifu.rs         座標表記・SGF・RenjuPortal
src/vcf/blackforbiddenmove.rs
                         独立性の高い再帰禁手判定
src/vcf/solver.rs         判定呼出・キャッシュ・詰み探索
src/ui/board.rs           egui描画とアプリ操作
third_party/quintet       VCT探索
```

### 盤面・座標・履歴

- `src/board.rs:53`: `[Option<Player>;225]`。添字は `y*15+x`、左上 `(0,0)`、下向きにyが増加。表示は横A–O（Iを飛ばさない）、上15・下1です。
- `setup_grid`、`start_player`、`custom_position` と、`history` / `future_history` を持ちます。自由配置開始で現盤面を初期配置へ移し履歴をリセット。通常手順との分離は再利用価値が高いです。
- `place_stone` は盤内・空点を確認して手番を切り替えます。**禁手・終局を検査する対局ルールAPIではありません。** 検討用途の動作をSDKの厳密な対局着手へそのまま転用しない設計が必要です。
- 検索用 `core/hash_board.rs` は別のBoard。占有bitset `[u64;4]` と8つのu64ハッシュを増分更新しますが、黒白を復元する完全盤面ではありません。検証済みの内部処理用として使われています。
- `make_move_with_color` と通常 `undo_move` の組合せは任意色配置のUndo用として保証されません。通常Undoは手数の偶奇から色を推定します。

### 禁手

`src/vcf/blackforbiddenmove.rs:27` の `is_forbidden([u8;225],idx)` と、配置済み用 `placed_forbidden` が中心。値は空=0、黒=1、白=2です。四方向の連数、四の完成点、三の延長候補を調べ、延長手で再び禁手判定します。単純な文字列パターン照合だけの実装ではありません。

`is_forbidden` は着手地点を通るちょうど五連を先に許可します。しかし配置済みの内部入口は長連から判定するため、入口間で優先順位が異なります。また再帰中に「延長手で五連を作らない」という三の条件が明示されていません。具体的な比較結果は後述します。

空点以外・盤外で `None` を返すため、SDKの公開APIで `None = 合法` と単独解釈してはいけません。境界検証を別途行う必要があります。

### 棋譜・木・検索

- `core/node.rs:103`: `RenLibNode {hash,parent,child,sibling,move_info}`。24バイトのアリーナ形式、IDはu32、無効IDは `u32::MAX`。座標・深さをpackしています。コメント等はノード外のTextPoolを共有。
- テキストプールはハッシュ衝突後に実バイトを比較します。ただしノード側 `node_texts:u32` に二つの16bitテキストIDを入れる経路があり、大量テキストの上限をSDKで明示する必要があります。
- `.lib` は親子兄弟とコメント・ラベルを持つ木を保持します。`.db` は石配置主体で、パーサーが親子を再構成し、ライターは対称同一局面をまとめます。**DBから元の着手履歴を一意に取り戻せるわけではありません。**
- `main.rs:1413` のDB現在局面検索はcanonical hashから代表ノードを引きます。SDKで全棋譜の出現箇所を保持するには `key -> Vec<Occurrence>` と完全盤面照合が必要です。
- SQLiteによる汎用の局面検索は確認できません。`.db` という拡張子はSQLiteを意味しません。
- SGFは `exportkifu.rs:48` が `GM[1]SZ[15]` を出力、`:67` の読込は着手の座標列を収集します。分岐を木にせず直列化してしまう例を再現しました。メタデータ、初期配置、コメント、色指定、変化の完全保存には使えません。
- RenjuPortal V1/V2、連続座標文字列を処理します。座標入力は不明文字や不正な一部を飛ばす寛容な処理のため、厳密なインポートには診断情報が必要です。

### 8対称・ハッシュ

`core/zobrist.rs` の中心 `(7,7)` に対する8変換を使用。乱数表はseed `0x123456789ABCDEF0`、LCG乗数 `6364136223846793005`、加数 **1**。8方向のhashの最小値をcanonical hashとします。手番・ルール・初期局面の文脈は含みません。

なおDB出力は `writer.rs:292` 付近から黒白座標リストの辞書順で正規化します。**viewer内でも「最小hashの向き」と「DBファイルへ書く向き」は別方針**です。番号体系と正規化の選び方を混同しないことが必要です。

### テスト・既知の制約

盤面には自由配置・Undo/Redoの既存単体テストがあります。main、設定、VCFThreatにもinline testがありますが、今回viewer全体・VCT探索のテストは実行していません。独立した `tests/` ディレクトリはありません。

今回確認した制約: SGFの分岐喪失、短すぎるLIB入力を成功扱いする入口、DB読込中断の一部が正常終了と区別しにくい構造、hashだけの照合、公開用でないunsafe更新入口。これらは既存アプリを今回修正する指示ではなく、抽出時に封じる課題です。

## 3. YixinGUI

### 構成と盤面

React 19 / TypeScript 5.8 / Vite 7 / Tauri 2 / Rust 2021。`src/Board.tsx`、`src-tauri/src/{board,engine,game,settings}`、独立 `record-viewer-core` が主な再利用候補です。

Rust盤面は `[[u8;15];15]`、`cells[y][x]`、左上原点。通常の座標表示はviewerと一致。`Board::put` が黒の禁手を検査しますが、手番や終局状態は `game` 側です。

### エンジンの実際の起動と通信

| 項目 | ローカル実装 |
|---|---|
| 起動 | `engine/process.rs:93`: `Command::new(exe_path).args(args).current_dir(working_directory)`。shellを通さずstdin/stdout/stderrをpipe。WindowsはCREATE_NO_WINDOW |
| Rapfi設定 | exe同名 `.toml` があり明示 `--config` がなければ `--config <絶対パス>` を付加 |
| 入出力 | CRLFでまとめ書き・flush。stdout/stderrを別スレッドで読み、slot/instance/時刻を付けてmpsc通知 |
| 初期化 | `START 15` → OK、ABOUT、INFO群。Yixin互換と標準Gomocupを分ける |
| 対局 | BEGIN、TURN、または着手順を保持したBOARD...DONE。BOARDの色は送信相手の自石=1、相手=2 |
| 研究 | `game/ai_analysis.rs:590`: YXBOARD...DONE とYXNBEST。**Rapfi研究盤面は実色、Yixinは自石/相手**という既存分岐がある |
| 時間 | TIME_LEFT / TIMEOUT_TURN等。Rapfi旧版はABOUTから検出し、TIME_LEFT=0の意味の差を吸収 |
| 探索出力 | `engine/parser.rs`: Ready、最終Move、SearchInfo、Message、Error等。MultiPV、評価、depth/nodes/nps、PVを解析 |
| 座標の差 | Yixinの括弧PV、native Rapfiの研究PV、KataGomoのIを飛ばすGTP表記を個別補正 |
| 異常出力 | stderrは評価情報として許可する一部を除き制御応答・最終着手にはしない |
| 停止 | processのshutdownはEND→800ms待機→kill→wait。Dropもkill/wait。研究制御はキャンセルフラグとworker終了を持つ |
| 交錯対策 | 対局側でinstance/search_id/開始時刻を検査。単なるstdoutキューの空読みだけではない |

標準Gomocupでは連珠は `INFO rule 4`。Yixin拡張の2と同一視して全エンジンへ送らないでください。[Gomocup一次仕様](https://plastovicka.github.io/protocl2en.htm) と [RapfiのRULE処理](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/command/gomocup.cpp) を照合しました。

旧調査 `REFERENCE_ANALYSIS.md` の「このアプリは2を送る」という記述だけでは現在の全プロファイルを説明できません。現在の `settings::ProtocolCompatibility` は標準4 / Yixin2を切り替えます。

### 棋譜・検索・変化

- `game/history.rs` はschema付きJSON。対局設定、エンジン識別、時計などアプリ固有データも含むためSDKの標準JSONにはそのまましません。
- `game/record.rs` のSGF読込は構文を辿り、通常対局では主手順を抽出。
- `record-viewer-core` は独自 `renjuGames schemaVersion=1` XML、SGFの複数path、名前、結果、評価を保持。SGF setup `AB/AW/AE/PL` は未対応として拒否します。コメント付き汎用SGF ASTではありません。
- `positions.rs` は2bit石配置を `[u64;8]` に格納。canonical配列をキーに出現 game/path/ply/orientation を保持し、候補手を逆変換。hashだけで等値判定しない点を再利用します。現状は通常交互手順から手番を暗黙に得ており、任意配置・ルール混在には拡張が必要です。
- ツリーはpathの列として扱う部分があり、全path共有prefixや安定ノードIDを持つ編集APIの代替にはなりません。

### 描画

`src/Board.tsx` はSVG、星、石、手数、最終手、ラベル、候補、研究MultiPVを描画します。しかしTauri invoke、対局phase、統計表示と結合しています。描画を抽出してprops入力に変更する必要があります。直接の矢印編集・汎用マーカー機能を完成済みとは確認していません。

### テスト・未実測

盤面603例、出力パーサーの実エンジン形式テスト、モックエンジン、初期化・時間切れ・再起動のテスト、CDPスクリプトが存在します。今回、パーサー・盤面・record-coreの一部を実行しました。実エンジン起動、プロセス異常終了、タイムアウトの統合テスト、GUI全体は未実行です。

## 4. 補助比較プロジェクト

| 項目 | ankirenju | renjudarabase |
|---|---|---|
| 技術・構成 | React/Vite/Tauri、`crates/renju-core`、`src-tauri/store.rs` | Rust workspaceの `renju_core` / `renju_import` / `renju_index` / experimental mate、React/Tauri apps |
| 盤面 | `[u8;225]`、`Position {x,y}`、自由な手番のGame状態はない | `[Option<Stone>;225]`、手番は石数偶奇。任意配置で明示手番を持てない |
| 座標 | a1=(0,0)、描画はy反転 | a1=(0,0)。viewerの表記パーサーとは上下が逆 |
| 棋譜 | deck/routeのJSON、手順文字列 | RenjuNet RIF XML、独自game XML、PGN、PSQ等のimportモジュール |
| 禁手 | viewerの判定ファイルはバイト同一。ラッパーは長連を先行チェック | `renju_core` 自体に正式禁手判定なし。experimental探索やthreat_srcに別実装がある |
| 8対称 | TS/record-core側と同系の番号 | 変換式・番号はviewerと同じだがハッシュLCGの加数が異なる |
| 検索 | `same_position` / `matching_symmetry`、deck内route共有 | `HashMap<PositionKey,IndexedPosition>`、出現game/ply/変換、候補統計とフィルタ |
| 永続化 | sqlx SQLite。decks/nodes/edges/routes/route_edges/comments/results等 | 調査した検索indexはメモリ。開局登録・解析キャッシュ等は独自形式。汎用SQLite局面indexとは確認できず |
| 変化 | DAG状のedge共有とroute別経路 | 通常棋譜主体。threat_srcにviewer由来のtree/parserの重複 |
| テスト | Rust core 6例、SQLite in-memory、JSON/分岐テスト群 | core座標・対称、import/indexのinline test群。今回全体未実行 |

暗記カードの `forbidden_kind` は同じ黒着手が五連と長連を同時に作る場合、viewerの公開入口と結果が違うことを実行確認しました。判定ファイルのコピーが同じでもラッパーが仕様を変えます。

`renjudarabase` のLCG加数は `1442695040888963407`。同じseed・対称式でもviewerの既存hashとは互換ではありません。また解析cacheの `hash:move_count:side`、開局の `Bxx,yy|Wxx,yy...` は別のキー方式です。

旧WebビューアはJavaScript/Vite/Capacitor、chunk化したtyped arrayにノードとhash chain、DB元キーを保持します。Rust化の出発点は既にviewerにあるため、この旧JS実装への巻戻しは提案しません。

renju-studioはReact/vinext/Tauri、TSの `Int8Array(225)` とRust探索盤面を持ち、禁手ロジックが複製されています。TS/Rust parityや探索benchmarkはありますが、両方の一致だけでは規則上の正しさを保証しません。探索・戦略評価を共通SDKのMVPに含めません。

## 5. 実行で確認した差

参照データ: `YixinGUI/src-tauri/src/board/reference_cases.json`。603件、現在のローカル期待値。RIFが認証した独立公式テスト集ではありません。

| 観点 | viewer | 比較結果・意味 |
|---|---|---|
| 603例 | **601/603一致** | YixinGUIは603/603。zero-based case 225=L10、245=G4の2例でviewerが三三、期待値/Yixinは合法 |
| 判定コピー | ankiとバイト同一 | 入口ラッパーで五連+長連の結果は変わる |
| SGF変化 | `B[hh](W[ii])(W[jj])` を3手列にする | 2本の変化が一つの手順になるため、そのままの共通化は禁止 |
| 3バイトLIB | `parse_all` がOk | 厳密な読込結果と完全性診断を追加する |
| 黒A15一石の旧hash | `01ea9646dd4cfdad` | database coreは `4cdff0e9bebcbb3f`。そのまま付け替え不可 |
| D4 | 全225点の全8変換は全単射、合成を全検査 | 変換関数の抽出候補として適切 |
| LIB往復 | 小さい分岐・root comment・labelを保持 | 一つの人工fixture。全既存ファイルの往復互換を保証する結果ではない |

規則根拠は、三の延長時に五連を同時完成させないという定義、五連と禁手の同時成立、再帰的な三の検査です。[RIF International Rules §3・§9.1–9.3](https://www.renju.net/rifrules/)

採用方針はviewerの判定を抽出し、この2例と配置済み入口の優先順位を独立した修正単位にすることです。Yixinの結果を無条件のoracleにはしません。

## 6. 再利用候補の選定

| 機能 | 採用の出発点 | 正確性・性能・保守性・再利用性からの理由と条件 |
|---|---|---|
| 盤面・自由配置・Undo | viewer `board.rs` | 初期配置を履歴から分離済み。検証APIを追加し、UI状態と研究用配置を公開型で明確化 |
| 禁手 | **viewer `blackforbiddenmove.rs`** | OS/GUI非依存で再帰実装を再利用可能。既知差を修正・テスト化してから対局APIへ接続。性能は未比較実測 |
| 座標・8対称 | **viewer `zobrist.rs` / `exportkifu.rs`** | 既存互換性を優先。番号固定、安全なCoord入口、inverseを追加 |
| 高速hash | viewer増分更新 | 増分・事前変換テーブルの利点を残す。ただしhashだけで盤面一致としない |
| tree | viewer arena / parent-child-sibling | 大きいLIBを扱う既存構造を再利用。ノードIDと局面IDを分離、圧縮型は内部最適化とし公開APIに固定しない |
| LIB/DB | viewer parser/writer | 既存資産との整合を優先。encoding、BTXT、DBマージを維持し、不完全読込と変換損失を明示 |
| SGF | viewerとの互換プロファイル＋Yixin構文解析の再利用 | viewerの単純読込では変化が失われる。Yixinのescape・tree走査を基にsetup/annotation/unknown property対応を拡張 |
| JSON | 新しい共通schema。既存JSONをadapterで読む | 二つの既存JSONは対局設定・暗記結果を含む別目的の形式。正規schemaの新設に理由がある |
| React描画 | viewerの表示仕様を基準、Yixin SVG部を抽出 | eguiのコードはReactへ直接リンクできない。既存SVGを再利用して移植量を抑え、invoke/phase/統計依存を除去 |
| タッチ | anki BoardのPointerEvent処理 | スクロール・ドラッグ時の誤着手防止を再利用。座標変換はviewer方式へadapterを通す |
| エンジン | **Yixin process/parser + game/ai_analysisのcommand生成** | 実際のengine差分・旧版時間互換・世代IDがある。大会/時計/配信/LLM処理を持ち込まない |
| 局面index | viewer hash基盤＋Yixin positionsの出現管理 | hashで絞り完全石配置で一致。全history/pathを残す。databaseの統計全体はSDKへ入れない |
| SQLite | ankiのtransaction・migration運用を参考 | 現行テーブルは暗記固有。局面/出現のschemaだけを別途設計し、SQLx/Tauriをcoreへ伝搬させない |

viewer側のライセンス表示はGPL-3.0、Quintetは別途MIT、フォントはOFL等です。エンジン・重み・GUIの許諾を一括して同じものと扱わない設計にします。

## 7. ライセンスの確認範囲

| 対象 | 確認できた内容 | 残る確認 |
|---|---|---|
| viewer | Cargo.toml / LICENSE / READMEはGPL-3.0表示 | 抽出する各ファイルの第三者由来・著作権表示を台帳化 |
| Quintet | THIRD_PARTY_NOTICESにMIT本文 | solverをMVPに含めず、将来導入時にnoticeを継承 |
| YixinGUIの今回参照コード | rootにLICENSEファイルは検出できず | 利用者自身のコードと参照元由来部分の権利・配布方針を確認 |
| Rapfi engine | 公式repositoryにGPL-3.0表示 | ローカルexe各版の対応source、同梱DLL/重み/bookの条件を別確認 |
| Yixin engine | 作者配布ページに非商用利用条件 | 使うengineの配布版・同封条件を確認。GUIのBSDとは別 |
| KataGomo等その他engine | 今回、各配布packageのlicenseまでは確認できず | adapterに名前があっても本体の許諾確認済みとはしない |

RapfiとYixinの一次情報: [Rapfi配布条件](https://github.com/dotb1ue/rapfi#terms-of-use)、[Yixin作者ページ](https://www.aiexp.info/pages/yixin.html)。Yixin-Board GUIのSimplified BSDをYixin engine本体に適用しません。

ローカル参照フォルダで見つかった実行ファイルは `YixinGUI\engines\Rapfi2025\{Rapfi2025,pbrain-rapfi21,pbrain-rapfi24}.exe`、`YixinGUI\engines\rapfi-repro\Rapfi2025.exe`、`YixinGUI\engines\katagomo-test\Katagomo2026.exe` 等です。同フォルダ内のLICENSE/READMEは検出されませんでした。`tournament-test\not-an-engine.exe` は試験用のため対応engineに数えません。

これらの実配布packageのLICENSE、対応source/配布元を確定できないものは未確認として残します。Embryo/AlphaGomoku/PentaZen/Jaxはparserやprofileの対応記述を確認した範囲で、今回のフォルダから実配布版を特定していません。追加の実機検証に必要なのは各engineの**実際のexe・config・重み・同封LICENSEが揃ったフォルダ**です。
