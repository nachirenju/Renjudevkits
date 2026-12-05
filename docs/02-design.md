# 推奨設計・ロードマップ

状態: 提案。今回SDK本体を実装しない。設計確認後に段階ごとに進める。

## 1. 設計の中心

基準実装は **renju_viewer**。盤面と禁手を一から書き直さず、既存の小さいモジュールを抽出する。エンジン処理だけは指定どおりYixinGUIを基準とする。差のある実装の多数決はしない。

「盤の石配置」「合法性を含む対局状態」「棋譜上の出現ノード」を別にする。同じ局面が複数の棋譜・変化に現れても、出現ノードを統合しない。通常の着手、閲覧の再生、研究の自由配置には別のAPIを用意する。

ルールはRust側を一つの正本とする。Reactは表示された石から独自の禁手や手番を推定しない。WASMとTauriは同じcoreを呼び出す。実行時にLLM、ネットワーク、AIサービスは必要ない。

## 2. 初期パッケージ構成

```text
renju_library/
  Cargo.toml                 # 実装段階に作るworkspace
  crates/
    renju-core/              # board / rules / forbidden / coords / symmetry / hash
    renju-record/            # tree / formats / in-memory position index
    renju-engine/            # protocol / adapters / session / native transport
    renju-wasm/              # Web境界。core/recordの型を検証して呼ぶ
  packages/
    ui/                      # @renju/ui: React SVG renderer
    sdk/                     # TS API facade・DTO、WASM/Tauri backend
  examples/
    basic-react/             # coreをWASMで利用
    basic-tauri/             # 上記画面＋native engine。コマンドは薄く保つ
  docs/
  AGENTS.md                  # 実装開始時に草案を確定
```

最初に存在させるのは `renju-core` だけ。後続段階で必要なパッケージを追加する。tree/formatsは別moduleとして境界を保ちつつ `renju-record` に置く。巨大LIBを含む実データで依存・メモリの問題が出た時に分割する。

`renju-store` はSQLiteが必要になる段階で追加。アプリからは同一の検索要求・結果型を使えるようにするが、最初から汎用DB trait群は作らない。coreにSQLite、async runtime、Tauri、egui、Reactを入れない。

```mermaid
flowchart TD
  App[新規アプリ / サンプル] --> UI[React @renju/ui]
  App --> TS[TypeScript SDK facade]
  TS --> WASM[renju-wasm]
  TS --> Tauri[アプリの薄いTauri commands]
  WASM --> Record[renju-record: tree / formats / memory index]
  WASM --> Core[renju-core]
  Tauri --> Record
  Tauri --> Core
  Tauri --> Engine[renju-engine: sessions / adapters]
  Record --> Core
  Engine --> Core
  Engine --> Native[native process transport]
  Store[後続: renju-store / SQLite] --> Record
  App --> Store
```

矢印は利用依存。native transportの実装はstdin/stdoutとプロセス生存だけを扱い、coreの盤面・ルールを知らない。engineの上位アダプターがcore座標をwire形式へ変換する。UIはserializableな表示DTOとイベントだけを受ける。

依存の初期方針: coreの通常ビルドは標準ライブラリ中心、serdeは境界用のoptional feature候補。recordはserde/encoding_rs/byteorder/lz4_flex等の既存依存を継承。rayonはnative importのoptional最適化としWeb必須依存にしない。engineは既存のthread/mpscベースから始め、Tokio移行を前提にしない。

## 3. ルールと自由配置

| 操作 | 責務 |
|---|---|
| `BoardEditor::set/remove` | 空点以外への置換、石数不均衡、白からの手順開始を研究用に扱う。手番を自動推測しない |
| `Game::inspect/play` | 盤外・占有・手番・終局・対象ルールでの合法性を検査。失敗時は状態を変更しない |
| `Record::replay` | 棋譜を表示する。合法性検証の結果を返し、保存データを勝手に修正しない |
| `History::undo/redo` | 初期局面・開始手番・判定結果を含めて戻す。新規着手後は直線履歴のRedoを破棄 |
| `TreeCursor::back/forward` | 木の枝を選んで移動。新規枝の追加で既存の他枝を消さない |

RIFの石の規則では黒のちょうど五連を優先、五連なしの長連・四四・禁じられた三三を反則、白は五連以上を勝ちとして扱う。三の延長条件は再帰的に検査する。[RIF規則 §3・§9](https://www.renju.net/rifrules/)

判定で共有する順番は、構造上の着手可否→その着手を通る五連→禁手→残る勝敗、とする。ただし五目並べのルールには禁手を入れない。`Freestyle`（両色5以上）と `ExactFive`（両色ちょうど5）を区別する。

**「連珠の石の規則」と「競技の開局手順・交換・珠型・提示珠数」は別責務。** MVPは `Renju + FreePlay` と通常交互着手を対象にする。RIF競技規則全体やSoosorv/Taraguchi/Swap2の完全対応とは表示しない。パスや反則申告・時計による裁定も初回実装からは除外し、未対応入力には明示エラーを返す。

過去の棋譜に残る禁手着手を読み込めることと、現在の対局でその手を許可することは別。対局GUIが禁手を入力前に拒否するか、実着手による反則負けとして受理するかは裁定層の方針であり、幾何学的な禁手判定を変更しない。

## 4. 禁手判定の抽出方法

1. viewerの現コードを、旧結果を再現する回帰基準として固定する。
2. 盤外・占有点・石値の不正を、合法と区別できる型で公開する。
3. 既知2例と「三の延長手で五連ができるケース」を、根拠つき期待値として追加する。
4. `is_forbidden` と配置済み入口の五連優先を統一する。solver側の使い方にも影響するので単独commitにする。
5. 同方向に二つの四、同じ四の両端、盤端、禁手による見かけの三、入れ子の三三を追加する。
6. 既存版との差を一覧化し、規則根拠のない差は実装を確定せず保留にする。

既存の再帰を維持し、深さ制限やタイムアウトに到達しただけで三三と断定しない。資源制限を導入するなら判定不能のエラーとして返す。memo化等の最適化は正しい結果の固定後に計測してから行う。

既存603例とYixinの実装は共通祖先を持つ可能性があり、完全に独立した正解資料とは見なさない。特に四の重複排除と、三の延長方向と成立した達四の方向の対応は追加監査が必要。

## 5. 8対称と局面キー

viewerの8変換の番号・LCG定数を維持する。黒白交換は含めない。現行の `LegacyViewerHash` はそのまま再現し、既存ファイル・データの暗黙変換はしない。

SDK用の別キーは以下を含める:

- schema/key policyのバージョン
- 盤サイズ15
- 石の規則とその意味のバージョン
- 開局等の合法手文脈（MVPではFreePlayのみ）
- 明示的な次手番
- 黒白を区別した225点の完全配置

新しい正規化はviewerの最小hash方針を維持し、同hashの向きが複数あれば完全配置のpack値、最後にviewerの変換番号でtie-breakする案。返り値に `to_canonical` と逆変換を含める。

完全配置は1点2bitの57バイト（最後の未使用bitは0）。旧hashは絞込み・互換用、等値性は完全配置と文脈で確認する。u64をJavaScript Numberへ渡さず、固定桁hex文字列にする。

局面indexにはqueryとhitそれぞれの向きを保持する。過去の候補手 `m` を現在の向きへ戻す式:

```text
display_move = inverse(query.to_canonical)(hit.to_canonical(m))
```

盤面自体が対称なときの向きは一意ではない。tie-breakを固定して再現可能にし、候補手の対称同値クラスを全方向へ自動展開する処理はMVPに入れない。木やengineへ送る着手順は正規化の都合で並べ替えない。

## 6. 棋譜・変化・ファイル形式

共通正本は `GameRecord {metadata, root_position, tree, extensions}`。単なる `Vec<Coord>` を標準棋譜としない。ノードに明示色の着手・配置操作・注釈・評価を持たせる。[API案](03-api-draft.md)参照。

- LIBの親子兄弟アリーナを基に、安定したNodeIdと順序付きchildrenを持つ編集APIへまとめる。公開APIに24byte配置や16bitテキスト制限を固定しない。
- 対局者名、日時、大会名、結果、コメント、タグ、候補、評価・PVを標準字段にする。エンジン設定、大会集計、暗記結果は拡張かアプリ側。
- ノードの注釈と、全棋譜で共有したい局面知識を混同しない。初期段階は注釈をノードに保存し、共有知識は後続の別機能とする。
- `.db` を出力する際の履歴統合や注釈衝突は変換損失として報告する。元treeを書き換えない。
- JSONにschemaVersion、座標規約、rule、完全なroot、treeを含める。未知のschemaを推測して読まない。
- SGFの標準出力は `FF[4]GM[4]SZ[15]CA[UTF-8]`。viewer旧出力の `GM[1]` は明示legacy import profileで扱い、警告を残す。一般のGo SGFを自動的に連珠と解釈しない。[SGF公式GM定義](https://www.red-bean.com/sgf/properties.html#GM)
- SGFは括弧・escapeを扱う構文木を使い、コメント、変化、setup、PL、ラベル、矢印等の対応を段階的に増やす。未対応propertyは可能な範囲でextensionsに保持。棋譜の構文読込と合法性検査を分ける。

再利用コードの読込が途中で止まったときは `ImportReport {complete:false,...}` を返す。部分結果を完全な棋譜として保存・上書きしない。サイズ/深さ/展開後バイト上限は呼出側が設定可能にする。

## 7. React共通盤面

viewerの既定座標・盤面の見せ方に合わせる。YixinのSVGを描画資産として再利用し、ankiのPointerEventのタッチ処理を取り込む。

| 必要機能 | 方針 |
|---|---|
| 盤・星・石・座標 | controlled props。描画サイズはCSS/SVG viewBox、論理盤サイズは15固定 |
| 手数・最終手 | 呼出元から番号とlastMoveを渡す。盤上の石数から再構成しない |
| 候補・禁手表示 | core/index/engineの結果をオーバーレイとして受ける。UIで計算しない |
| 色・サイズ | themeと石半径比、CSSサイズ。15以外へのルール拡張と区別 |
| 矢印・マーカー・注釈 | 構造化したoverlay props。編集は `onAnnotationIntent` を返す |
| 閲覧・編集 | `interaction='readonly'|'play'|'setup'|'annotate'`。readonlyは全操作イベントを抑止 |
| 入力 | PointerEvent、pointer cancel、ドラッグ/スクロール誤着手防止、キーボード選択 |
| レスポンシブ | 正方形viewBox、実表示座標から交点へ変換、向き変換を双方向で使用 |

`invoke`、ファイル選択、engine起動、対局phase、勝率計算をUIコンポーネントに置かない。候補点にクリック可能な表示があっても、最終的な着手の可否は必ずcoreが判断する。

## 8. エンジン設計

`EngineSession`、`ProtocolAdapter`、`NativeTransport` を分離する。初期adapterはGomocup標準、Rapfi、Yixin。未知engineは標準adapterと明示能力設定を使い、ファイル名の推測だけを永続仕様にしない。

状態機械:

```text
Stopped -> Starting -> Ready -> Thinking -> Ready
                              -> Cancelling -> Ready または Stopped
全状態 -> Failed -> Stopped
```

各イベントにengine ID、プロセス世代、request ID、root局面キーを付ける。プロトコルにrequest IDがないengineでは、同一プロセスの古い出力を完全には識別できない。cancel後の再同期が保証できなければプロセスを終了して再起動する。キューを空にするだけで保証しない。

標準の最初の対応はspawn、START、ABOUT、INFO、履歴付きBOARD、最終手・探索情報、deadline、cancel、END/kill/wait。TURN最適化とnative MultiPVは次の小さい単位で追加する。cancelは「止められた/終了した」を完了まで確認する。

通常BOARDは送信先基準の色、Rapfi研究YXBOARDは実色という差をadapterに閉じ込める。標準BOARDが着手要求を伴うこともAPIで明確にする。単なるposition setterと勘違いしない。[Gomocup仕様](https://plastovicka.github.io/protocl2en.htm)、[Rapfi実装](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/command/gomocup.cpp)

自由配置に本来の履歴がない場合、RenjuのBOARD向けに架空の着手順を作らない。MVPでは `HistoryRequired` として拒否し、任意配置対応はengine別の確認済み能力として追加する。

timeoutは初期化・探索・終了で別に持つ。stdout/stderrは別に継続排出、行長とイベントキューを制限する。更新情報はまとめても、最終手・エラー・終了通知は落とさない。stdin書込みが詰まってもUIやdeadline監視を止めない。

score、mate、WDL、probabilityを別型にし、評価視点・raw値・engine識別を残す。表示換算したRapfiの勝率を他engineの勝率や裁定用の確率として比較しない。解析cacheは局面だけでなくengine/設定/制限、必要なら着手履歴も含む入力を識別する。

engine本体・NNUE重み・bookは同梱しない。ユーザー指定の実行ファイルと引数・作業ディレクトリを扱う。Webはnative exe起動を提供せず `UnsupportedPlatform`。AndroidもPC用exeは使えず、対応ABIのengineか別transportが必要。デスクトップAPIをそのままモバイル対応済みとはしない。

## 9. 局面検索とSQLite

まず `renju-record::index` のメモリindexを実装する。完全一致用keyと8対称canonical keyを区別し、各keyから `record_id,node_id,ply,to_canonical` の出現リストを引く。棋譜中の任意局面、複数棋譜・複数ノートを同じ入口で検索できるようにする。

後続SQLiteの概念schema:

```text
records(id, metadata_json, source_id, source_revision)
nodes(record_id, node_id, parent_id, sibling_order, action_json, annotation_json)
positions(id, key_version, full_key_blob UNIQUE)
occurrences(record_id, node_id, position_id, exact_key_blob, to_canonical, ply)
```

`positions` のdedupで `nodes` を削らない。`nodes(record_id,parent_id,sibling_order)`、`occurrences(position_id,record_id,node_id)`、`occurrences(exact_key_blob,record_id,node_id)` にindexを設ける。元棋譜は正本、positions/occurrencesは再構築可能な派生indexとする。

候補手の集計では「出現数」「異なる対局数」「変化数」を分ける。研究枝を実対局の勝敗分母に加えず、隣接plyや別候補の評価を流用しない。SQLではページングして全棋譜を毎回JSON送信しない。

1万局×平均80手ならroot込み約81万出現、最大225手なら約226万出現。これは容量計画の概算。実ファイルで構築時間・ピークメモリ・disk容量・warm/cold query p50/p95を測定してから性能目標を確定する。未計測の速度を保証しない。

## 10. ロードマップと完了条件

| 段階 | 実施内容 | 確認可能な完了条件 |
|---|---|---|
| 0: 今回 | 調査、比較、API案、移行案 | 本資料、再実行可能な監査、修正候補の明示。**設計確認までここで止める** |
| 1: 最初のcore MVP | viewer由来のCoord/Board/研究配置/履歴、禁手、勝敗、D4、旧hashと新key | GUI/OS非依存のRust利用例。603例＋独立規則fixture、全D4、Undo/Redo、手番/ルール違いのkeyテストが通る |
| 2: record | viewerのarena、LIB入出力、version付きJSON、mainline/枝編集、memory検索 | 分岐・コメント・同一局面別履歴を保持。LIB/JSONの意味的往復、壊れた入力の診断。DBはまずread-onlyを別単位で追加 |
| 3: UI/Web | 描画抽出、WASM/TS facade、Reactサンプル | 盤表示、通常手/自由配置、禁手表示、履歴移動、棋譜読込。マウス/タッチ/readonly/向き変換を検証 |
| 4: engine | Yixin transport/parser抽出、標準BOARD、Rapfi/Yixin差、timeout/cancel、複数session | モックの無応答/異常終了/古い応答/停止を検証。ユーザー指定engineで通信ログを確認できるTauriサンプル |
| 5: 完全な棋譜交換 | SGF tree/metadata/setup/annotation、DB export・loss report、追加XML/RIF/PSQ等 | SGF/LIB/JSON/DBの形式別互換表、実データfixture、変換損失を明示し元を保持 |
| 6: 大量検索・移行 | SQLite、段階migration、1万局benchmark、既存アプリ1つのadapter試験 | バックアップから復元、全出現を再構築、性能計測、移行前後の棋譜・注釈一致 |
| 7: 配布 | API凍結、version運用、サンプル/README、AGENTS確定 | 新規アプリが依存導入だけで利用、WASM/native parity、ライセンス台帳、CI |

各段階で変更を小さいcommitにする。原版抽出と規則修正を同じcommitに混ぜない。旧アプリを実際にSDKへ接続する変更は、対象アプリと段階が確認された後に行う。

Gitは利用者指定により当面private。今回はローカルcommitのみとし、公開remote・公開配布は作成しない。リモート作成が必要な段階でもprivateに限定し、配布ライセンスの検討と公開操作を混同しない。

## 11. 最初の実装範囲と利用可能MVPの違い

**次に実装すべき最小単位は段階1のcoreだけ。** 1crate、CLI/テスト利用例、API説明、根拠付き回帰fixture。React、Tauri、ファイル形式、engine、SQLite、VCF/VCT solverの移植は一緒に始めない。

「新規アプリを短時間で作れる最小の実用版」は段階1–4の組合せ。React盤、着手/禁手、LIBまたはJSON読込、native engine通信が同じサンプルで動くところを最初の統合リリースとする。SGF完全対応やDB書出しを完了済みとは呼ばない。

最終成果物との対応: ライブラリ→1/2/4/6、React盤→3、API仕様→各段階で案から実装版へ更新、テスト→全段階、サンプル→3/4、移行ガイド→6、AGENTS→1で暫定適用し7で配布版へ。

## 12. 判断事項・技術的リスク

| 判断事項 | 推奨案 | 未確定の理由・影響 |
|---|---|---|
| 正確性と旧禁手結果 | viewerを抽出し、根拠のある差は明示修正 | 過去結果を再計算で上書きしない。残る複雑パターンは独立fixtureが必要 |
| SDKの配布ライセンス | viewerのGPL-3.0表示を出発点に、移植元の来歴を確認 | MIT等への変更を自動決定しない。自身の権利と第三者由来部分の区別が必要 |
| SDK最初の対応ルール | Renju石規則＋FreePlay、Freestyle/ExactFiveを明示enum | 開局手順やパス・申告裁定を含む完全な競技運営は別段階 |
| キー互換 | 旧hashを維持し、新しいfull-state keyを併存 | hashから完全盤面や元の向きは復元できない。再indexが必要 |
| 初回アプリ移行 | SDKサンプルを先に完成、viewerへの薄いadapter試験を最初にする | 既存viewerのmain/solver/UI結合を一度に分解するとリスクが高い |
| LIB/DBの厳密互換 | 読込結果・書出し損失を報告、実ファイルで確認 | `.lib`全variant、DBのunknown字段・巨大text上限は未網羅 |
| engine対応範囲 | 初期は標準＋Rapfi/Yixinの明示profile、exe別smoke test | 同名engineでも版が異なる。protocol pdf本文は今回取得できず、実装・公式Gomocupとの照合範囲を越えて断定しない |
| 長期キーschema | rule意味のversionを含める | 規則修正が三の合法性を変える場合、評価cacheを同一視しない |
| 大規模・モバイル | 計測後に最適化、target別の能力表 | egui移植パッチ・process起動・SQLiteをcoreの依存に入れるとWeb展開が難しくなる |

ソースのGPL表示やエンジンの配布条件は別の問題。RapfiはGPL-3.0と公式に表示され、ネットワーク重みは別配布物です。Yixin公式ページはengineの非商用利用条件を掲げ、Yixin-Board GUIのSimplified BSDとは区別しています。[Rapfi公式](https://github.com/dotb1ue/rapfi#terms-of-use)、[Yixin作者ページ](https://www.aiexp.info/pages/yixin.html)

未解決の規則解釈が具体例で現れた場合は、その盤面・根拠・比較結果を提示して判断を求める。今回の調査を禁手アルゴリズムの完全な正当性証明として扱わない。
