# Phase 3 API・DTO・導入

局面パッケージ、問題・解答、編集Undo／Redo、作業保存、局面検索、画像出力の追加APIは[共通データと画像API](13-portable-workspace-images.md)を参照。

## TypeScript API

`@renju/sdk`の公開入口は`packages/renju-sdk-ts/src/index.ts`、型は`src/types.ts`。手書きの小さなwire型をRust DTOと実WASM／native比較テストで照合します。型生成基盤は未導入です。

| API | 意味 |
|---|---|
| `createWasmSdk({moduleUrl?,load?,initInput?,workerUrl?})` | 初期化済みPromise。既定`/wasm/renju_wasm.js`。探索Workerは`/wasm/tactics-worker.js`。失敗時は例外 |
| `createTauriSdk({invoke?,sessionId?})` | 同じSDK。既定global Tauri invokeとUUID。invokeを注入すればglobal API不要 |
| `subscribe(listener)` | 最新snapshotと以後の更新を通知。解除関数を返す |
| `geometry` | Rust生成の8方向forward／inverse／composeテーブル |
| `createGame(initial=null)` | 通常対局を新規作成、履歴をリセット。既存五連等はcoreで拒否 |
| `createRecord(initial=null, recordId=UUID)` | 研究棋譜を新規作成、root選択 |
| `convertToRecord(recordId=UUID)` | 通常対局を、現在位置・履歴・Redo先を保った研究棋譜へ変換 |
| `loadJson(text)` | schemaVersion 1を読み込み、root選択 |
| `loadNotation(text)` | `h8i9j10` 形式を空の連珠盤から黒白交互に再生し、最終手を表示する |
| `loadSgf(text,{legacy=false,index=0,mainlineEnd=false})` | collectionから指定1局。既定はルート。mainlineEndで主変化末尾。GM1は明示legacyのみ |
| `exportJson()` | `{text,losses}`。対局は初期配置＋実着手から棋譜へ変換 |
| `exportSgf(standard=false)` | 既定XSDK付き／trueで標準SGF。lossesを保存前に表示 |
| `play([x,y])` | coreで通常着手を検証。棋譜では現在ノードに子を追加 |
| `undo()`／`redo()` | 対局履歴の操作／棋譜の親・子へのカーソル移動 |
| `setSetupStone(at,cell,next=null)` | 棋譜専用。SetupDelta子ノード追加。0削除／1黒／2白、手番変更はnextで明示 |
| `inspectMove(at)` | `{legal,effect?,reason?}`。状態を変更しない。終局後も拒否 |
| `getForbiddenPoints()` | 黒の禁手座標と理由。白番でも黒の情報 |
| `getSnapshot()` | 描画用Snapshot |
| `detectPatterns()` | 現在盤面の五連・棒四・四・活三・二連を、revision付きのライン情報として取得。黒白両方。盤面は変更しない |
| `selectNode(node,strict=false)` | Structural／StrictGameで再生して選択。失敗時は元の選択を維持 |
| `appendVariation(parent,action)` | 明示的なMove／Setup／Pass、nullなら注釈ノード。研究用違反手もStructuralで保存 |
| `removeVariation(node)` | subtree削除。選択が削除対象なら親へ移動。root削除不可 |
| `promoteMainline(node)` | 同じ親の子配列の先頭へ移動 |
| `updateAnnotation(node,patch)` | 指定字段だけ更新。未指定のコメント・候補手・未知拡張は維持 |
| `getRecordTree()` | RustがシリアライズしたGameRecord。JSで別の正本を作らない |
| `dispose()` | 処理終了後にセッション解放。複数回呼出可 |

更新APIは最新Snapshotを返します。形式エラー・不正手・存在しないノード・古いrevisionは例外。失敗した操作はRustで全体を取り消します。getRecordTreeは棋譜専用です。

サンプルの「棋譜テキスト」で形式を選んで貼り付け、手動反映または自動反映を利用できます。文字棋譜の座標はviewerの `exportkifu.rs` と同じA1基準で、大文字・小文字、空白・カンマ・セミコロン区切りを受け付けます。文字棋譜は通常対局として反映し、盤外・重複・禁手・終局後の着手はエラーになります。SGFは研究棋譜として分岐・注釈・配置を保持します。自動反映は入力が約300ms止まった時点で実行し、編集中の不正な入力では最後に読み込めた盤面を保ちます。

AnnotationPatch: `comment? / candidates? / evaluations? / tags? / sgf? / extensions?`。配列とraw SGF mapは指定字段全体を置換、extensionsはキーをマージ。sdkBoard内の配列はその値全体を置換するため既存の値も渡します。

```ts
await sdk.createRecord();
await sdk.setSetupStone([7,7], 1, 'White');
const node = (await sdk.getSnapshot()).node_id!;
await sdk.updateAnnotation(node, {
  comment: '研究メモ',
  extensions: {sdkBoard: {
    markers: [{at:[6,6], text:'A', color:null}],
    arrows: [{from:[6,6], to:[8,8], color:'#ae2012'}]
  }}
});
const result = await sdk.exportSgf(true);
// lossesを表示してからtextを新規ファイルへ保存
```

対局を研究へ移す場合は`await sdk.convertToRecord()`で履歴と現在位置・Redo先を保ちます。`createRecord(snapshot.position)`は現在盤面を初期配置とする新しい棋譜で、過去の履歴は引き継ぎません。

## DTO・wire

Snapshotはrevision、mode、position、cells、side、last_move、move_numbers、forbidden、candidates、markers、arrows、annotations、record_id、node_id、status、capabilities、diagnosticsを持ちます。

- 座標は整数0〜14の[x,y]、indexはy*15+x。225セルは0／1／2。Rustのchecked CoordとTS境界で検証。
- NodeId、tree.next、revisionはu64範囲の10進**文字列**。RecordIdはアプリの文字列。NodeIdをNumberにしません。
- 評価のnodes／time_msや任意valueはPhase 2 JSONの数値のまま。2^53超をJSで再編集する精度は保証しません。巨大統計はraw／拡張内の文字列とし、保存はRust exportを使ってください。
- statusはContinue、DrawFullBoard、`{Win:{winner:'Black'|'White'}}`、正常対局と判断できない研究経路はnull。UIで勝ち筋を再判定しません。
- capabilitiesは操作の目安。play:trueでも全交点が合法とは限らず、最終検証はRust。
- Setup石には番号を付けず、置換・削除した交点の番号を消します。通常着手の累積番号は維持。Setup／Passで最終着手をリセット。
- raw SGFのLB／AR／SQ／CR／TR／MAをRustで検証してoverlayへ投影。未対応の圧縮範囲・不正座標は診断し、rawを保持。

Requestは`{revision:string|null,operation:Operation}`、Responseは`{ok,snapshot,data,error}`。revision:nullは低水準APIの明示的な前提なし操作。通常TS facadeは最新revisionを送り、セッションごとに非同期要求を直列化し、古い結果を拒否します。WASM初期化だけ共有し、局面・棋譜・カーソルは各インスタンスが所有します。

## RenjuBoard props

盤の幅は `size`、盤面の背景色は `theme.board` で指定します。`showCoordinates` で座標表示を切り替え、`coordinateSides` に `top` / `bottom` / `left` / `right` を組み合わせて表示する辺を選べます。既定は下・左です。サンプルの「表示設定」から変更でき、盤色と座標設定は画像出力にも反映されます。画像の寸法は画像出力側で指定します。

石の既定の陰影は Primla の見た目を参考にした SVG 描画です。光沢と落ち影を盤の SVG 内に定義するため、盤面画像の出力にも反映されます。

連形の`patterns`／`visiblePatternKinds`／`patternColors`と用語の定義・使用例は[連形検出・ライン表示](11-pattern-lines.md)を参照してください。

CSS依存なしのSVG。ReactとSDKの型・境界検証だけに依存し、Tauriやルール処理をimportしません。

| props | 内容 |
|---|---|
| snapshot, geometry | 必須。SDK由来の状態と座標テーブル |
| interaction | readonly／play／setup／annotate必須 |
| orientation=0 | viewerと同じD4番号0〜7。石の色は交換しない |
| size='100%' | numberまたはCSSサイズ。max-width100%、正方形viewBox |
| theme={} | board／grid／black／white／accent色、stoneScaleは0.2〜0.48。石の陰影は既定で有効。`stoneShading: false` で単色表示、`black`／`white` の指定色も各色の陰影に優先 |
| showNumbers／showCoordinates／showForbidden | 既定true |
| candidates／markers／arrows | snapshotの表示overlayを必要なら上書き。元座標で渡す |
| onPointIntent(at) | play／setup入力。呼出側がSDKへ渡す |
| onBackIntent() | 右クリック／Backspace。呼出側が戻る操作を選ぶ |
| onAnnotationIntent({kind:'point',at}) | 注釈の点選択。矢印の始終点等はアプリが管理 |

readonlyは全編集イベントを抑止し、フォーカス移動は可能。タップ／クリックはpointerupで1回だけ通知し、8px超の移動・キャンセル・複数接触では配置しません。上下スクロールを許可します。矢印キー／Enter／Space、交点aria-label、形による禁手×・候補点線・最終手の四角を備えます。スクリーンリーダー各製品の実機検証は未実施。

回転・反転はRustのlookup tableを使い、入力は逆変換して元座標を通知。`geometry.compose[orientation][1]`で回転、同[4]で反転します。TSにD4式を追加しません。

## アプリへの導入・移行

SDKのnpm workspaceを使うのが最小手順です。別のVite／Reactアプリではローカルfile依存にできます（レジストリへ公開しません）。

```json
{"dependencies": {
  "@renju/sdk":"file:../renjudevkit/packages/renju-sdk-ts",
  "@renju/ui":"file:../renjudevkit/packages/renju-ui",
  "react":"19.3.0", "react-dom":"19.3.0"
}}
```

両packageはTS sourceをexportするため、TS／TSXを変換できるbundlerが必要。同じSDK版を使い、生成WASMのJS／wasmを新アプリのpublic/wasmへ配置します。開発Viteでpublic JSのdynamic importが拒否される場合はサンプルのprebuilt-wasmミドルウェアを利用。配下URLではmoduleUrlを指定します。

Tauri側のCargoに`renju-tauri={path=".../crates/renju-tauri"}`を追加し、次を登録します。

```rust,ignore
tauri::Builder::default()
    .manage(renju_tauri::SessionStore::default())
    .invoke_handler(tauri::generate_handler![
        renju_tauri::renju_command, renju_tauri::renju_close_session,
        renju_tauri::renju_analyze, renju_tauri::renju_cancel_analysis
    ]);
```

既存invoke_handlerにはコマンドを統合。createTauriSdk({invoke})を使うか、サンプルのようにwithGlobalTauriを有効にします。同じsessionIdは同じ状態を共有するため、独立盤面は別IDにします。store上限128、不要なセッションはdispose。

既存アプリとの接続では座標系（viewerはy下向き、anki等はy上向きの場合あり）、盤面の所有者、形式を確認し、入口だけで適合します。SDK Snapshotへ別盤面・旧ハッシュ・盤面から推測した履歴を混ぜません。変換は新規ファイルへ行い、元データを残します。LIB／DBは今回対象外です。

## Threat・VCF追加API

`sdk.detectThreats(options, signal?)`、`sdk.findVcf(options, signal?)`、`sdk.findVcfVariations(options, signal?)`。`sdk.cancelAnalysis()`で中止。`RenjuBoard`の`analysis`へrevision付きreportを渡し、`variationIndex`で余詰手順、`replayLength`で表示する手数を指定します。盤面の石や棋譜は変更しません。[定義・制約と使用例](12-tactics.md)を参照してください。

## Primla VCT（Windows Tauri）

Tauriの既存のコマンド一覧に `renju_tauri::renju_vct_available` と
`renju_tauri::renju_find_vct` を追加します。`tauri.conf.json` の
`bundle.resources` に探索専用EXEを登録します。Windowsのリソースフォルダに
`primla-vct.exe` として配置されるよう、出力名を指定してください。

```json
{
  "bundle": {
    "resources": { "binaries/primla-vct.exe": "primla-vct.exe" }
  }
}
```

```ts
const sdk = await createTauriSdk({ invoke });
if (await sdk.isVctAvailable()) {
  const report = await sdk.findVct({ timeLimitMs: 5000 });
  if (report.status === "Proven") {
    console.log(report.mainLine.map((move) => move.label).join(" → "));
  }
}
```

探索対象はSDKの現在の連珠局面で、攻め側は手番です。探索中に局面が変わった場合は
結果を拒否し、返却する結果には局面のrevisionが付きます。
WASM版や、EXEを同梱しないTauriアプリでは `isVctAvailable()` はfalseです。
EXEの作り方は[Windows配布手順](10-pc-transfer.md)を参照してください。
