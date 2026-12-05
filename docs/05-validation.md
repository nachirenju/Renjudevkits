# 調査時の検証結果と実装段階のテスト計画

2026-11-13。SDK実装の合格結果ではなく、抽出候補となる既存ソースの確認です。

## 1. 実行結果

| 実行 | 結果 | 範囲 |
|---|---|---|
| `audit/Cargo.toml` のcargo test | **33 passed / 0 failed / 0 ignored** | viewer盤面、anki core、Yixin盤面・出力parser、調査用LIB往復/D4/入口差テスト |
| `audit/record-core/Cargo.toml` のcargo test | **39 passed / 0 failed / 0 ignored** | Yixin record-coreの既存テスト。XML、SGF変化/escape、完全局面検索、候補向き、評価root、streaming等 |
| 比較プログラム | 603件を比較 | viewer 601/603、Yixin 603/603、差2件 |
| ソース指紋 | 161ファイルのSHA-256記録 | [記録](../audit/source-fingerprints.json)。資料作成後に再照合し一致を確認 |

33+39はテスト実行数。盤面の同一テストが両方に含まれるため、72個の独立したテストがあるという意味ではありません。各603例を1件ずつ別testとして水増ししていません。

最初のハーネスcompileで `core` がRust標準crate名と曖昧になり失敗しました。ハーネス内のimportを `crate::core` に直して再実行し、33件が通りました。既存ソースの修正はありません。

db_coreはハッシュ比較の依存としてビルドしましたが、dependency内のunit testがこのcargo testで自動実行されたわけではありません。

## 2. 比較結果の読み方

機械可読結果: [audit/results.json](../audit/results.json)。case番号は**0始まり**です。

| case index | 候補(viewer xy) | 盤上表記 | viewer | Yixin / 現期待値 | 根拠の概要 |
|---|---|---|---|---|---|
| 225 | (11,5) | L10 | double-three | 合法 | 三の延長J12が別方向の五連を作るため、その三を数えない |
| 245 | (6,11) | G4 | double-three | 合法 | 延長H5がH8–H4の五連を作るため、その三を数えない |

元のstone集合はローカル参照JSONにあります。`YixinGUI/FIVE_RULE_FIX.md` にもこの2例の説明があります。今回の比較では元ファイルの期待値を編集していません。

RIFの三の定義、再帰検査、五連同時成立時の扱いを照合しました。viewerを抽出後に既知差を直す方針であり、他実装へ無条件に置換する根拠とはしません。[RIF一次規則](https://www.renju.net/rifrules/)

追加の実行確認:

- viewer全8変換が全225点で全単射。全64組の合成について全交点で `compose_t` と逐次適用が一致。
- ankiの判定ファイルとviewerの判定ファイルがバイト同一。
- それでもankiラッパーの五連+長連はviewer公開入口と異なる。
- 人工LIB fixtureでroot comment、ラベル、二つの子枝が意味的に往復。
- SGFの二つのW変化がviewerでは一つの3手列へ平坦化される。
- 3バイトのLIBがviewer `parse_all` で成功扱いになる。

これらは現状を確かめたprobeです。「不具合のある結果をassertで通した」ことをSDKの正当性テストの代わりにしません。SDK実装では正しい期待値を使う回帰テストに置き換えます。

## 3. 今回実行していないこと

既存アプリ全体のcargo test/build、全GUIのE2E、viewerのVCF/VCT全回帰、Android/iOS/Webビルド、実エンジン起動、process kill/timeout統合、1万局benchmark、実在の全LIB/DBの往復検証は未実行です。

実エンジンはbook/config/cacheを書き換えることがあるため、調査段階では起動していません。既存の通信コード・モック・protocol一次仕様を読み取り、出力parserのテストを実行したところまでです。配置されているexeが公式ソースの特定版と同一かも保証していません。

## 4. 実装段階の必須回帰

### Core / rules

- 全225座標、index/label roundtrip、盤外・不正JSON/FFI、入力石値3/255の拒否。
- 着手成功/失敗の原子性、明示手番、Undo/Redoで盤面・hash・turn・終局が全復元。新しい手で直線Redoを破棄。
- 初期配置をUndoで消さない、白からの手順、同色置換/削除、setupとmove countの区別。
- 黒のexact five、白のfive/overline、五目freestyle/exactの相違、盤面full、終局後の通常手拒否。
- 五連+長連/四四/三三、候補外の既存五連が禁手を免除しない例。

### 禁手

- 603例をbaselineとして引継ぎ、2例の根拠と期待値を固定。元の期待値を都合よく合わせない。
- 三三/四四/長連の基本、同方向に二つの四、達四の両端を二つの四と誤数しない例。
- 禁手になる延長を持つ見かけの三、延長手で五連になる三、再帰的な偽三、盤端・対角の複雑交差。
- 全fixtureにD4を施して分類不変。配置済み/未配置の入口結果の一致。
- 入力盤面の不変、再帰枝の配置復元、memo有無の結果一致。
- 由来の異なる手作り局面を規則条項とともに追加。外部engineとの不一致は調査に使い、engineを唯一の正解としない。
- 深い再帰や計算量制限に達した場合は判定不能として返し、禁手・合法へ丸めない。

### D4 / keys

- identity、inverse、composition、全単射を全225点で検査。
- 黒白を交換しない。手番・規則・文脈が違えば異なるkey。
- 8対称でcanonical key一致、対称でない配置や色交換では不一致。
- 同じ配置への異なる着手順は局面key一致、treeのNodeIdとOccurrenceは別。
- 増分hashと再計算の一致、旧LCGのgolden値、packのbit/endianness/unused-bit、JSへのu64文字列。
- 意図的にhashが衝突するテストdoubleで完全配置照合、同hash向きのtie-breakと候補逆変換を検査。

### Formats / tree / persistence

- LIB root/sentinel、兄弟順、削除ノード、comment/label、文字encodingをfixture化。巨大TextPoolの境界。
- DB plain/LZ4、UTF-8 metadata、BTXT、同局面マージ、unknown字段、途中切断、展開上限。
- SGF collection/branch/escaped bracket/backslash/改行、明示色、白開始、AB/AW/AE/PL、comment、label、arrow、metadata。
- formatで表現できない情報はloss report、未知schemaはerror。初期配置や変化を黙って落とさない。
- JSON/treeのcycle、無効親/子、重複ID、同局面別枝、mainline変更、subtree削除で他枝不変。
- 原本を保持した移行、transaction rollback、schema version、途中停止後の再開と切戻し。

### Engine

既存 `src-tauri/src/bin/mock_engine.rs` とparser fixtureを再利用し、SDK専用の小さいintegration fixtureへ分離する。

| 事象 | 合格条件 |
|---|---|
| START無応答、初期化途中exit | InitializationTimeout/Exitedを区別しchildを回収 |
| 思考無応答、pipe切断、不正座標/占有/禁手 | 明示error、盤面は未変更、deadline後に処理が残らない |
| stdout大量行、長い行、stderr大量出力 | メモリ上限内、deadlockなし、最終手を落とさない |
| stdinを読まないchild | writeが詰まってもcancel/deadlineとshutdownが完了 |
| cancel直後の古いbest、再起動後の旧generation | 次requestへ適用されない。同期保証なしのengineは再起動 |
| END無視、異常exit、孫process | timeout後kill/wait、必要なWindows Job/process groupで残存検査 |
| 複数engineの同時応答 | engine ID/世代/request/rootが混ざらない |
| engine別protocol | standard rule4 / Yixin2、BOARD自他色、研究YXBOARD差、旧Rapfi時間、PV座標をgolden通信列で検証 |

実engine smoke testは実行ファイルhash・ABOUT・設定hash・OS/CPU・ログを記録し、テスト用作業ディレクトリを使用する。sourceの動作が分かっても、全engine版を対応済みとはしない。

### UI / cross-platform

- rendererがcoreと同じxyを返す。D4後クリック/タッチを逆変換。
- 盤内境界、CSS縮小、ハイDPI、タッチスクロール/drag/cancel、複数pointer、キーボード。
- readonlyの全編集intent抑止、stone number/last/candidate/arrow/label重なりとtheme。
- nativeとWASMで共通fixtureのplay/forbidden/keys/record結果一致。
- SQLiteなしのWeb buildとnative engine不在のWebを能力表示で区別。

## 5. 性能の確認方法

現時点で実装間のベンチマークは行っていません。24byteノード、増分hash、streaming、bit-packed indexはコード構造からの利点であり、速度の実測順位ではありません。

実装後は同じデータ・release build・同じマシンで、禁手1点/全点、Undo、D4、LIB/DB parse、index構築、検索p50/p95、ピークメモリを測定。cold/warmと初回WASM起動を分けます。1万局以上の実データで出現数・枝数・root数を記録し、推定値と実測値を混同しません。
