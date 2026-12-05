# 共通データ・作業保存・盤面画像

2026-11-17追加。新しいアプリは作らず、SDKと既存basic-viewerにAPIの使用例を追加しました。既存の棋譜JSON／SGFのschemaは変更しません。coreの禁手・座標・対称処理も変更しません。

## 1. 局面パッケージ

Rust: renju-recordの`PositionPackage`、`SourceRef`、`NumberedPoint`、`read_position_package`、`write_position_package`。TS: `exportPosition(orientation=0)`、`importPosition(text, recordId?)`。

| JSON字段 | 意味 |
|---|---|
| format / schemaVersion | `renju-position` / `1`。未知のversionは拒否 |
| position | 既存Position。225セル、明示的な手番・ルール・FreePlay |
| orientation | viewerのT0..T7。保存座標は常に元の向きのまま |
| source | 元のrecordId／nodeId。外部参照であり、その棋譜の存在を保証しない |
| annotations | 既存NodeAnnotations。コメント、候補、評価、SGF、sdkBoard等を保持 |
| moveNumbers / lastMove | 明示された表示情報。着手履歴を再構築する材料にはしない |
| その他の字段 | 拡張として往復保持 |

表示方向だけを保存し、石・候補・矢印・未知拡張の座標を勝手に回転しません。読込時の番号は重複交点・重複番号・空点・範囲外を拒否します。番号は1..100000。パッケージを読み込むと研究棋譜の初期配置になります。元の着手履歴やRedoは生成しません。番号・最終着手は初期ノードの表示情報として保持し、研究の追加ノードで通常の履歴番号に混ぜません。

未知拡張を含む元パッケージは新棋譜の`sdkPositionPackage`拡張へ保存。初期ノードを再exportすると元のsource・番号・拡張を保持し、編集後のコメントを反映します。別ノードのexportはそのノードの新しいsourceを返します。棋譜全体の移動には既存SDK JSON、作業継続には後述のworkspace形式を使います。

```ts
const packet = await sdk.exportPosition(3);
// packet.textを保存／別のSDKへ渡す。元ファイルを上書きしない。
await anotherSdk.importPosition(packet.text);
const view = JSON.parse(packet.text); // view.orientationを盤面propsへ渡す
```

`position_key(position, symmetric)`は保存可能な完全配置キーを生成します。`rpos1:<renju|freestyle|exact-five>:<b|w>:free:<225桁の012>`。symmetric=trueはcoreのcanonicalizeで正規化してから同じcodecへ渡します。`position_from_key`で復元可能。手番・ルールを含み、黒白交換はしません。旧乱数ハッシュを変更・変換したものではなく、棋譜ノードのIDにも使いません。8対称の同点は既存coreの最小T番号を採用。

## 2. 問題と解答

補足: 既存棋譜の`sdkPositionPackage`字段も信頼せず、規格・番号・初期配置の一致とrootの無着手を検証してから表示に使います。不正なreserved拡張は番号・最終着手の表示へ反映せず、棋譜のraw拡張としては保持します。

Rust: `Puzzle`、`PuzzleGoal`、`SolutionEvidence`、`AnswerReport`、`read_puzzle`／`write_puzzle`。TS: `validatePuzzle(text)`、`checkPuzzleAnswer(text, moves, orientation=0)`。

`format=renju-puzzle`、`schemaVersion=1`。id、initial(PositionPackage)、solver(黒白)、goal、solutions(GameRecord)、acceptedNodes(NodeId文字列配列)、answersComplete、evidenceを持ちます。GameRecordを再利用し、注釈ノード、分岐順、主変化、明示色と別々の着手順を保持します。新しい解答ツリーを重複実装しません。

goalは`firstMove`（1手）、`sequence`（手順）、`reachPosition {target,symmetric}`、`vcf {attacker}`。reachPositionは入力をcoreで合法再生し、登録手順と異なっても目標局面へ到達すればaccepted。vcfは問題の目的を宣言するもので、ここでは登録解答との一致を確認するだけです。任意の入力手順がVCFであることを独立に証明するAPIではありません。探索が必要な場合は既存findVcf／findVcfVariationsを呼びます。

解答は通常の合法着手と注釈ノードに限定。setup／passを解答手順として扱いません。問題初期局面とsolutions.initialは一致、solverは初期手番と一致させます。acceptedNodesまでをStrictGameで再生・検証。未知の拡張・開局情報は保存しますが、タラグチ10等の開局進行は実装しません。

evidenceにはauthor、method(`authored` / `vcf` / `vcfVariations`)、status(`authored` / `found` / `partial`)、maxDepth、timeLimitMsと拡張を保持します。これは来歴の申告であり、検索結果の真正性や完全性を検証済みとする署名ではありません。探索由来の結果ではanswersComplete=trueを許可しません。特にpartialを全解と見なしません。作者が解答一覧を完備したと宣言する場合だけauthored＋answersComplete=trueを使います。

結果statusはaccepted（登録解答／目標一致）、prefix（登録解答の途中）、mismatch（作者が完備を宣言した一覧と不一致）、unknown（一覧未完備で不明）。basisはregisteredLine / targetPosition。入力の不正座標・誤った色・禁手等はエラー。表示向きの入力座標はcoreの逆対称変換で戻し、UIで合法性を再実装しません。

## 3. 編集Undo／Redo

`editUndo()`／`editRedo()`はコメント、自由配置、着手・注釈・分岐の追加／削除、主変化の切り替えを取り消します。既存`undo()`／`redo()`は着手履歴／棋譜ノードの移動を継続します。`getEditingState()`はcanUndo、canRedo、dirtyを返します。

Rust sessionが編集前後のModelを保持し、失敗した操作は履歴へ入れません。復元時もrevisionは増加、NodeId allocatorの最大値を保持して削除・取消後のID再利用を防ぎます。新規編集で編集Redoを消去。新規作成、読込、対局から研究への変換、作業復元で編集履歴をリセットします。履歴は最大32スナップショット、合計JSON換算16 MiBを目安に古いものから破棄。大きな単一棋譜では編集Undoを保持できない場合があります。履歴のメモリ上限はシリアライズサイズの目安で、プロセスRAMの厳密な上限ではありません。

## 4. 作業保存とバックアップ

`captureDocument()`は`{text,revision}`を返し、`restoreDocument(text)`で復元します。format=renju-workspace、schemaVersion=1。通常対局と研究棋譜を区別し、初期盤面、棋譜、現在ノード、通常対局の未再生手／研究のRedo経路を保存します。編集Undoのスタックと実行中の探索は保存しません。トップレベル拡張は保持。通常対局のpayloadに表現できない注釈・拡張を混入した場合は黙って捨てず拒否します。

```ts
const storage = browserWorkspaceStorage(); // またはtauriWorkspaceStorage(invoke)
await sdk.saveWorkspace(storage, 'research');
await sdk.loadWorkspace(storage, 'research');
await sdk.loadWorkspace(storage, 'research', true); // 1世代前のバックアップ
const stop = autoSaveWorkspace(sdk, storage, 'research', {
  delayMs: 500, onError: showSaveError,
});
// アプリ終了時: stop(); await sdk.dispose();
```

保存とRustのqueueを分け、保存中も編集できます。保存完了時のrevisionを照合し、古い保存が終わっても新しい編集を保存済みにしません。戻り値は`{revision,current}`。保存失敗は例外でdirtyを維持。保存は同じSDK内で直列化し、disposeは進行中の保存を待ちます。別SDK／別ウィンドウが同じ保存キーへ同時に書く運用は未対応です。

自動保存は明示opt-in。既定で書き込みません。元棋譜ファイルを上書きしません。dirtyは最後に端末保存・復元したworkspace全体との比較で、カーソルやNodeId予約値の変化も含みます。画像保存やJSONのダウンロード開始を、作業保存済みとして扱いません。

Browser adapterはlocalStorageを使用。1世代前を別キーで保存し、クォータや権限エラーを呼出側へ返します。Tauri adapterはアプリ固有のappLocalData/sdk-workspaces下へ保存。キーは英数字・`_`・`-`の1..64文字で、任意パスをIPCで受けません。同じディレクトリの一時ファイルへ書込み・sync後に置換し、旧内容をpreviousへ保存。両adapterとも前回版の復元は明示操作で行います。ストレージのremoveは現在版とpreviousの両方を削除するAPIです。画面のテーマなどアプリ固有設定はアプリが管理します。

## 5. 局面検索

Rust `PositionIndex::insert_record/replace_record/remove_record/search`。TS `searchRecords(records, symmetric=true)`は現在局面を検索します。完全一致／8対称一致は既存coreのExactKey／CanonicalKeyを利用。石配置だけでなく手番・ルールも照合します。

結果は元のposition、annotations、source(recordId,nodeId)、toQuery(元座標→検索局面の向き)です。異なる棋譜・異なる着手順のノードを統合しません。候補や矢印は元の向きで返し、表示するときにtoQueryをgeometry.forwardへ適用します。複数の向きが一致する場合は最小T番号を返し、候補の自動合算はしません。

今回はメモリ内の共通検索APIです。TSの一括呼出は都度indexを作り、Rustではindexを保持できます。上限100000局面。index作成は既存Structural replayを各ノードへ適用するため、長い一本道では構築コストが大きくなります。約1万局の永続化・高速一括構築・SQLite・部分一致検索は後続作業です。

## 6. 画像生成と出力先

`@renju/ui/image`が公開する`renderBoardSvg(props, pixels=1024)`／`createBoardImage(props,{format,pixels})`は既存RenjuBoardをそのまま描画します。盤面の二重実装、DOMのスクリーンショット、ルールの再判定はしません。PNGはSVGをCanvasでラスタライズ。SVGは単独ファイルとして保存可能。sizeは128..4096整数、既定1024。出力にはformat、Blob、width／height、revisionを保持します。

向き、盤色、石、座標、手順番号、最後の手、候補、マーカー、矢印、表示対象の連形とThreat／VCFのプレビューをpropsどおり含めます。revision不一致の解析結果は盤面と同様に出しません。クリック時に渡した盤面を固定して生成し、完了時点の別盤面へすり替えません。描画外のコメント欄・アプリ全画面は含みません。フォントは端末環境のSVG表示に依存します。外部画像・外部URLのfill等は移植可能な画像に含めず、エラーにします。

```ts
import {createBoardImage,browserImageOutput} from '@renju/ui/image';
const output = browserImageOutput(); // またはtauriImageOutput(invoke)
// 端末保存: SVGもPNGも可能
await output.save(await createBoardImage(boardProps, {format:'svg',pixels:1024}));
// クリップボード: 明示クリックの中で開始し、先にawaitしない
await output.copy(createBoardImage(boardProps, {format:'png',pixels:1024}));
```

**端末保存とクリップボードコピーは独立した操作です。** コピーが使えない場合に勝手にファイル保存へ切り替えたり、画像の代わりにテキストをコピーしたりしません。

Browser保存はdownloadStartedを返し、ユーザーが実際に保存を完了したとは断定しません。Tauri保存はOSダイアログで選んだファイルだけを書込み、saved／cancelledを返します。PNG／SVGの拡張子を確認し、一時ファイルから置換。クリップボードは両方ともPNGの画像データ。BrowserはSecure Context、Clipboard API、明示的なユーザー操作と権限が必要で、拒否・未対応は例外。TauriはOSの画像クリップボードへ渡します。Android／iOSでのnative画像コピーは保証しません。

Tauri登録に`renju_tauri::dialog::init()`、`renju_tauri::clipboard::init()`のpluginと、`renju_save_board_image`、`renju_copy_board_image`、`renju_workspace_storage`のcommandを追加します。公式仕様: [Dialog](https://v2.tauri.app/plugin/dialog/)、[Clipboard](https://v2.tauri.app/plugin/clipboard/)。

## 出所と再利用

Position、Game、8対称、局面キーの意味は既存core、解答の変化管理と再生は既存record、状態の正本とtransactionは既存session、画像は既存RenjuBoardを利用。今回のコードはこれらをつなぐ共通化で、別の禁手・座標・描画・探索を実装していません。新規アプリ、エンジン通信、LIB／DB parser、converterは追加していません。ライセンスはlicensing.mdを継続します。

## 検証記録

最終の0.1.3 NSISを一時インストールして起動し、画像クリップボード・作業保存・previousと既存機能を確認。アンインストールも成功しました。端末保存のダイアログ操作は上記の対話テストで別途確認しています。

* cargo build／test／fmt --check／clippy --all-targets -D warnings成功。Rustは単体・統合68件とdoc-test 3件、計71件。603局面×8方向の既存禁手回帰を含みます。
* npm typecheck／build／test成功。TSは14件。局面・編集・作業保存の実WASM／native結果一致、保存失敗と保存中の編集、unknown拡張、異なる手順、8方向の問題解答を確認。
* ブラウザ12件成功。実PNG／SVGのダウンロード、寸法・ピクセル、PNGのClipboardItem、棋譜の非変更、既存の盤面・棋譜・連形・探索を検証。SVGの文字エスケープ、外部URL拒否、古いrevisionの解析非表示も検証しました。
* verify-native.ps1成功。実WebView2→Rust→OSで640×640の画像クリップボードを読み戻して確認。独立した検証キーでappLocalDataの現在版・previous保存と削除を確認。利用者の既存保存キーを試験に流用しません。
* Windows保存ダイアログは対話モードで実操作し、SDK内test-outputへPNGを保存、ファイルの640×640寸法を検証。二回目のダイアログではキャンセル表示を確認。再実行は`verify-native.ps1 -TestScript scripts/verify-image-dialog.mjs -Interactive`で、保存先の入力とキャンセル操作が必要です。通常の非表示起動はダイアログ検証に使いません。
* 参照viewer／VCFの保存済み6ファイルはverify-tactics-sources.mjsでSHA-256不変を確認。元アプリ、元棋譜、coreの規則コードは変更していません。

hardlinkを使えない環境のincremental cache警告はcopyへのfallbackで、ビルドや検証は成功しています。macOS／Linux／Androidのnative保存・コピーと、未導入WebView2の新PC導入は今回の実機検証範囲外です。
