# 現在盤面の連形検出・ライン表示

2026-11-17。Rustの`Position::detect_patterns()`とTSの`sdk.detectPatterns()`、React盤面への表示propsを追加しました。手番にかかわらず黒・白の両方を調べ、盤面・棋譜・revisionを変更しません。エンジン探索やPhase 4は追加していません。

## 分類

`X`は同色石、`.`は空点、`#`は相手石または盤端です。

| 種類 / PatternKind | 今回の定義 | 標準色 |
|---|---|---|
| 五連 / five | 現行ルールで勝ちになる最大の連続列。連珠の黒はちょうど5、白は5以上。Freestyleは両色5以上、ExactFiveは両色ちょうど5 | 紫 |
| 棒四 / straightFour | `.XXXX.`のような連続四で、両端がそれぞれ合法な五連完成点。1組の四として返す | 赤 |
| 四 / four | 棒四以外の四。`#XXXX.`、`XX.XX`、`XXX.X`等、合法な完成点が1か所あるもの | 茶橙 |
| 活三 / openThree | 同じ3石を含む棒四へ合法手で進めるもの。連続三と飛び三を含む。三を伸ばす手が同時に五連を完成する場合は除外 | 青 |
| 連（二連）/ two | 同じ2石と追加石を含む活三へ合法手で進めるもの。`XX`、`X.X`、`X..X`を含み、相手石・盤端・禁手によって伸びないものは除外 | 緑 |

「棒四」は、相手の1手の受けで両方の完成点を塞げない連続四として、RIFのSTRAIGHT FOURに対応させています。「五連から任意の1石を除く」という表現だけでは飛び四も含むため、本実装では受けの余地によって上記の2分類へ分けます。

[RIF §3のFOUR／STRAIGHT FOUR／THREE、§9.1〜9.3](https://www.renju.net/rifrules/)を参照。二連はRIFの禁手項目として新しく定義したものではなく、利用者の「活三から任意の1石を除く」を合法な到達可能性で具体化したSDKの分類です。

禁手のため棒四にできない黒の見かけの三は活三に含めません。二連も、黒が禁手を打たないと活三にならない場合は含めません。判定は既存の`Position::inspect`を呼び、三三・四四・長連や五連優先をこのmoduleへ重複実装していません。

## API

```rust,ignore
use renju_core::{PatternKind, PatternLine};
let patterns: Vec<PatternLine> = position.detect_patterns();
let fours = patterns.iter().filter(|p| p.kind == PatternKind::Four);
```

PatternLineは`kind`、`stone`、`stones: Vec<Coord>`、`extensions: Vec<Coord>`を持ちます。stonesは実在する石だけを直線上の順序で返します。飛び形の空点に架空の石を追加しません。extensionsは四なら勝ちの完成点、活三なら棒四への延長点、二連なら活三への延長点、五連なら空配列です。

同じ石の組に複数の延長点がある場合はまとめます。棒四を2個の四として重複表示せず、異なる石の組や方向は別の形として保持します。既存の五連の部分列を四として重ねて返しません。

```tsx
import {createWasmSdk, type PatternKind} from '@renju/sdk';
import {RenjuBoard, PATTERN_STYLES} from '@renju/ui';

const sdk = await createWasmSdk(); // または createTauriSdk()
const report = await sdk.detectPatterns();
const visible: PatternKind[] = ['straightFour', 'four', 'openThree'];
<RenjuBoard snapshot={snapshot} geometry={sdk.geometry} interaction="readonly"
  patterns={report.revision === snapshot.revision ? report.patterns : []}
  visiblePatternKinds={visible}/>
```

- wire commandは`getPatterns`。返却dataは`{revision: string, patterns: PatternLine[]}`。Snapshotの棋譜・盤面schemaは変更していません。
- TSは`validatePatternReport`で種類・色・座標・石数・延長点数・共線性等を検証。`detectPatterns()`は返却Snapshotとrevision、実在石・空点の一致も確認します。
- 連形は必要なときにだけ検出します。通常のSnapshot取得すべてに多段の形判定を追加しません。
- 非同期queueは既存SDKを利用。アプリでもreportのrevisionと最新snapshotを照合して、古い盤面の線を表示しないようにします。
- `RenjuBoard.patterns`の既定は空。データを渡せば既定で全種類を表示。`visiblePatternKinds=[]`なら全非表示、配列に指定した種類だけを表示します。
- `patternColors`で色を上書きできます。既定の色・ラベル・線種は`PATTERN_STYLES`、種類一覧はSDKの`PATTERN_KINDS`を使用します。
- 枠線・薄い帯・中心線は石と手順番号の下に描画。石や入力判定を置き換えず、回転・反転は既存Rust座標テーブルに追従します。線種・ラベルも併用し、色だけに依存しません。

## デモ

盤の上にある「現在の盤面の連形」で各チェックを選択するか、「すべて表示」を押します。着手、自由配置、ノード選択、Undo／Redoに追従して再検出します。閲覧専用でも表示切替は可能です。

「連形の例を開く」は`public/patterns.sgf`を読みます。上から黒の五連、白の棒四、黒の片止まり四、白の活三、黒の二連を置いた人工研究配置で、別方向の二連も検出されます。既に五連があるため通常対局としての診断が出るのは意図どおりです。元ファイルやユーザーの棋譜は変更しません。

## 再利用と互換性

- viewer `src/vcf/solver.rs::four_patterns`の5マス窓、`valid_straight_four`の6マス窓・両端確認の方針を再利用。既存の真偽値・個数APIではラインの石と延長点を返せないため、SDKのchecked Coordで座標付きの走査・集約を追加しました。solverや探索キャッシュ全体はコピーしていません。
- 活三の合法性は、Phase 1で再利用・検証済みのcore禁手判定を呼びます。新しい単純パターン表で禁手を置き換えていません。
- 方向ごとの勝ち判定を既存`Board::wins`からprivate helperへ抽出し、Gameと連形検出で共有。ルールの条件式自体は変更なし。603局面×8方向の回帰を再実行しました。
- GUI、OS、DB、エンジン、LLMの依存はcoreへ追加なし。第三者依存の追加なし。GPL表示・非公開個人利用と未確定来歴の扱いを維持します。
- 連形は派生表示データなので棋譜へ書き込みません。JSON／SGF、局面キー、IDの形式は変更なし。WASM資産はSDKと同じ版へ再ビルドしてください。

## 検証と制約

Rustの追加テスト7件で、五連・長連のルール差、棒四の集約、片止まり／飛び四、飛び三、間隔0〜2の二連、盤端・相手石、禁手で伸びない三、別方向の同時五連、両色・8対称・盤面不変を検証。期待値は人工配置をRIF定義と上記二連定義に照らしたもので、既存solverとの単なる一致検査ではありません。Coreの禁手判定そのものの根拠・限界はPhase 1台帳を継承します。

実WASMとnativeの全Response比較にgetPatternsを追加。TSは検出API・revision・両色・不正座標・盤面変更後の結果を検証。Edgeでは全種類・色・個別／一括切替・配置変更とUndo・8対称の端点を検証し、Windowsネイティブ版でも表示切替を確認しました。画面もスクリーンショットで確認しています。

実行結果はRustテスト計40件（既存603×8の回帰を含む）、TSテスト7件、ブラウザ8件が成功。cargo build／fmt／clippy、TypeScript型検査、WASM・frontend buildとWindowsネイティブ実操作も成功。Cargoのhard-link不可時のcopy警告は環境由来で、コードのclippy警告はありません。

デモのPC移行用インストーラーは0.1.1として更新済み。インストールしたreleaseアプリでも五種類の検出・切替と従来操作を確認し、アンインストールも成功しました。ライブラリ本体とUIのsource APIを利用するアプリでは、同じSDK版のRust／TS／WASMを組み合わせてください。

これは現在盤面の形の検出であり、相手の別の勝ち筋を含む必勝探索、現在の配置に至った過去の着手の合法性、開局進行の検証ではありません。研究配置や終局後でも局所的な形を返します。黒の長連を五連と表示しない等、ルールに従った有効形を返すため、禁手を無視した見た目だけの形を全列挙するモードは今回追加していません。
