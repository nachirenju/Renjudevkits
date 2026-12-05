# Renju SDK ライセンス監査

## 2026-12-05 ソース公開前の再確認

今回の公開対象はSDK・デモのソース。到達可能なGit履歴のファイル名を検査し、除外した603局面とその詳細、旧SGF fixture、外部エンジンや旧配布物のバイナリが含まれないことを確認した。MIT本文には `nachirenju` の著作権表示があり、npmのSDK・UIにも同じ本文を収録している。第三者ライブラリはlockfileを通じて取得する。四追いのC++接続は既存のRust探索を呼ぶSDKコードで、第三者依存の追加はない。この確認はリポジトリのソースに対するもので、ビルド済み成果物の再配布条件は別途適用される。

## 2026-11-29 ソース公開候補の確認

対象は初回コミット `fada3c3` を基準とする本リポジトリのソース。SDK・デモの自作コード、SGF実装とviewer由来コードは権利者の申告に基づきMIT。依存物は取得先と版を `Cargo.lock` と `package-lock.json` に記録し、取得した第三者コードの許諾は各々のまま扱う。インストーラーの配布は予定していない。

- `git ls-files` で、603局面原本、603局面からの2局面詳細、由来未確認のSGF fixture、旧履歴bundle、DLL、EXE、WASM、node_modulesが追跡対象にないことを確認した。SGF互換テストは人工データに置換した。
- demoの4つのSGFは人工配置とファイル本文に記載され、`demo.json` はSDKのfixture生成例である。`icon.ico` はPhase 3の台帳で盤色と石をプログラム生成した自作画像と記録されている。原版検証コードはviewerおよびVCFプロジェクト由来で、権利者による自作の申告に基づく。
- `cargo metadata --locked --offline` の外部パッケージ478件は全ターゲット・開発依存を含む。MPL-2.0が7件、`r-efi` 5.3.0／6.0.0が `MIT OR Apache-2.0 OR LGPL-2.1-or-later` と表示される。ORは代替条件、ANDは併用条件。これらは依存関係の宣言であり、このリポジトリ内への第三者コードの収録を意味しない。全対象で解決グラフが同じになるわけではない。
- npm lockfileに登録されたバージョン付き第三者パッケージ92件はMIT、Apache-2.0または両者の選択、BSD-3-Clause、ISCの表示。optional・開発依存を含む。React／React DOMはデモの依存で、`@renju/ui` ではpeer dependencyとして指定する。
- npmの `@renju/sdk` と `@renju/ui` にMIT本文を追加し、`npm pack --dry-run --offline --ignore-scripts` の両方でLICENSEの収録を確認した。Cargoのcoreとffiも `cargo package --list` に各LICENSE-MITが含まれることを確認した。

リポジトリを公開する場合は、初回コミットの作者情報を含む公開内容を確認する。ソースを利用者がビルドしてJS、WASM、DLLなどを配布するときは、その成果物に含まれる第三者コードの条件と通知を確認する。[MIT](https://opensource.org/license/mit)、[MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/)。この確認は依存物のmanifest、採取した由来記録と追跡ファイルに基づくものであり、全履歴・第三者全版の独立監査ではない。

## 公開候補のソース構成

SDKとデモはソースで収録し、React等の依存物はlockfileに基づいて取得する。ビルド済みWASM、DLL、インストーラー、node_modulesは収録しない。利用者が権利を確認したSDKのコードはMIT。第三者の依存物には各ライセンスが適用される。公開しない603局面、その2局面の詳細、および由来を確認できない旧SGF fixtureは収録していない。旧SGF形式は人工の2手を使って検証する。以下の記録にある配布物やローカル検証資産は、このソース候補に含まれない。

## 2026-11-28 依存物と配布物の再確認

対象は現在の作業ツリーと `Cargo.lock`、`package-lock.json`。SDKの自作コード・UI・デモは権利者の指示に基づきMIT。過去時点の監査記述は後述の履歴であり、現在のライセンス表示ではない。画面の旧表示をMITに更新した。第三者のコード・データの許諾はそれぞれ適用される。

| 対象 | 今回の確認 | 配布時の確認 |
|---|---|---|
| Windows C++ DLL `renju-ffi` | `cargo tree --locked --offline -p renju-ffi --target x86_64-pc-windows-msvc -e normal`。外部依存はserde、serde_json、rustc-hash等。表示上はMIT／Apache-2.0等で、`unicode-ident` はUnicode-3.0を併記。ツリーにはproc-macroも含む | 実際にDLLに含まれるものを特定し、対応する著作権表示・許諾文を配布する。ツリーのみではリンク後の実体を確定できない |
| WASM `renju-wasm` | 同じ方法で `wasm32-unknown-unknown`、`-e normal,build` を確認。wasm-bindgen、serde等と `unicode-ident` のUnicode-3.0。GPL／LGPL／AGPL／MPLのmanifest表示は当該ツリーで検出されなかった | 生成JS・WASMと、そこに含まれる依存物の通知を実ビルドごとに確認する |
| SQLite `renju-storage` | Windows `-e normal,build` でrusqlite 0.43.0、libsqlite3-sys 0.40.0はMIT表示。bundled featureを利用しSQLiteをビルドする | SQLite本体の許諾・同梱通知も対象に含める。Rust crateのmanifestだけでSQLite本体の条件を判断しない |
| Windows Tauri demo | Windows `-e normal,build` でMPL-2.0表示のoption-ext 0.2.0、cssparser 0.37.0、cssparser-macros 0.7.1、dtoa-short 0.3.5、selectors 0.38.0を検出。Unicode-3.0依存もある。GPL／LGPL／AGPLのmanifest表示は当該ツリーで検出されなかった | option-extは通常依存経路にも存在する。他はビルド経路も含む。実バイナリへの収録を確認し、MPL対象を含むときは対応ソースの提供方法と通知を整える。コンパイル経路の列挙はバイナリ収録の証明ではない |
| npm lockfile | `packages`の `node_modules/` でversionのある92件はMIT 74、Apache-2.0 OR MIT 12、Apache-2.0 4、BSD-3-Clause 1、ISC 1。optional・他プラットフォーム・開発依存を含む登録数 | React、react-dom、scheduler各19.3.0／0.28.0のローカルLICENSEはMetaのMIT表示。実際の配布JSに含まれるコードを確認して許諾文と著作権表示を含める。開発依存を全て実行時同梱とみなさない |
| 既存インストーラー | `releases/pc-transfer` のLICENSEは35,054 bytesの旧版。source.bundleは旧履歴のmasterを含む。現在のinstaller scriptはルートMIT LICENSEだけを出力先にコピーし、依存物の通知を生成していない | 古い成果物は今回のMIT公開版として使わない。新ビルドごとにReact等の通知、MPL対象のソース提供案内、WebView2／MSVC／NSISの実際の同梱条件を確認し、成果物に含める |
| 外部Primla | スクリプトに任意EXEを指定すると同梱する設計。SDK自体はそのEXEの来歴・ライセンスを検証しない | 指定する実際のEXEと対応ソース、第三者依存、通知を別途確認する。未同梱のビルドと結果を混同しない |

上記の依存関係は宣言値と解決グラフの確認であり、全依存物の個々のソース由来や最終リンク結果を保証しない。MIT表示のSDKであっても配布する第三者コードの表示は維持する。[MIT](https://opensource.org/license/mit)、[MPL 2.0 FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/)、[Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0.html)。

未解決の公開候補データは `docs/phase1-corrected-cases.json` の2局面と `crates/renju-record/tests/fixtures/yixin-export.sgf`。前者は公開しない603局面に含まれる。既存のGit履歴と `releases/pc-transfer/renju-sdk-source.bundle` にも旧データが残るため、公開候補の履歴・成果物には含めない。

## 2026-11-26 公開候補の再確認

公開候補の名称は `Renju-Primula-devkit`。利用者はSDKの自作コードとviewer由来コードをMITとし、著作権者が本人であると確認した。ルートとRust・npmのmanifestはMIT表示。SGFの機能と個別の棋譜データは別に扱う。

603例の原本は現在の作業ツリーから削除されているが、旧Git履歴には存在する。さらに `docs/phase1-corrected-cases.json` は603例からの2局面を含む。新しい公開用履歴に双方を含めないため、公開候補の作成時にそのファイルも除外し、参照する文書を調整する。ローカル原本は維持する。

`crates/renju-record/tests/fixtures/yixin-export.sgf` はYixinGUIから採取された2手のデータで、元のデータの公開許諾は未確認。SGF機能のMIT許諾とは別に確認するか、公開候補から除いて人工fixtureに置き換える。Rust・npmの依存物は各自のライセンスを維持し、バイナリ配布では実際に含まれる依存物の通知とソース提供条件を確認する。MPL-2.0対象のバイナリを含む場合は同ライセンス第3.2節を確認する。

README等に残った旧GPL表示を更新した。デモ画面には旧表示が残る。新リポジトリの作成時点では `gh` コマンドが利用できず、GitHub連携ツールも確認できていない。未確認事項を解消し、接続手段を確立した後に非公開リポジトリを作成する。

## 2026-11-25 利用者による公開範囲の確認

利用者はSGF処理とviewer由来のSDKコードをMITとし、第三者依存物を除くSDKの著作権者は本人のみと説明した。著作権者表記にはローカルGitの作者名 `nachirenju` を使用した。旧版の許諾と第三者の条件は各々維持する。SGFを扱う機能と、個々の棋譜データの権利は別に確認する。

603局面のデータは公開対象から除外し、作業環境の `target/private-fixtures/reference_cases.json` に退避した。ローカル比較は環境変数 `RENJU_PRIVATE_REFERENCE_CASES` にそのファイルを指定すると実行できる。環境変数なしでは該当テストは比較を実行せず終了する。過去のGitコミットには元データが残っているため、履歴を含めた公開には別途対応が必要。

## 2026-11-24 SDK全体のMIT表示

利用者の指示により、SDKの自作コード、TypeScriptのSDK・UI、デモをMITとし、ルートと各パッケージの表示を統一した。旧版の条件は当時の履歴に記録されている。第三者依存・検証用データの許諾は個別に適用され、以下の出所確認は引き続き必要。旧版に付与されたGPL許諾は維持される。

## 2026-11-24 自作Rust crateのMIT表示

`renju-ffi` の C ABI と C++ ヘッダーは SDK 向けの新規実装で、MIT 表示と本文を付けている。実行時の直接依存は既存の `renju-session`。DLL の配布物では session 経由の依存と通知も確認する。[C++／C API](14-cpp-api.md)

利用者の自作・権利者の申告とMIT表示の指示に基づき、`renju-core`、`renju-record`、`renju-tactics`、`renju-session`、`renju-tauri`、`renju-wasm`、`renju-storage` の自作コードにMIT許諾を追加し、各manifestをMITへ変更した。各crateにMIT本文を置く。過去にGPLで提供された版の権利と既存GPL本文は維持する。以下の監査は過去時点の記録。

テスト原本・実棋譜等の第三者データはこの申告の対象と推定しない。UI・デモの参照元とnpmの表示は引き続き個別確認を要する。Rust依存ではTauri関連にMPL-2.0の部品があり、当該条件と著作権通知を維持する。依存一覧は portable-rust-dependencies.json、製品版への同梱状況は対象ビルドで再確認する。旧viewerのRapfi由来LIB／DBはSDKに追加しない。著作権表示の `Renju SDK contributors` は現時点の仮表記で、配布時に権利者の希望表記と照合する。

## 2026-11-24 利用者からの来歴確認

利用者は、前回確認した `renju-core` の禁手判定、`renju-record` の SGF、`renju-tactics` の viewer 由来処理・VCF 余詰、および session／Tauri を含む対象について自作であると説明した。これは利用者から得た来歴情報として記録し、以下の過去の未確認記述は調査時点の記録として読む。MIT版への収録に向けた根拠となる。

個別の第三者依存、既存の著作権表示、テスト用原本・棋譜データ、配布する成果物の構成と通知は引き続き確認する。今回の発言では既存のGPL表示やLICENSEを変更していない。

監査基準は 2026-11-19 のローカル `master`、`7572c83d5574a675d2d0b42894a804d5c04fb239`。Phase 3 の `15fc75d` 以降に連形、Threat／VCF、共通局面検索、作業保存、画像出力が追加されている。作業ツリーには別作業の棋譜表記・UI 関連の未コミット変更がある。依存関係は監査開始時の lockfile と照合した。

**第三者へのクローズドソース配布は保留。** 現行 SDK の manifest は `GPL-3.0` 表示。利用者は旧 viewer が自身のプロジェクトであり、Rapfi の LIB 読み込みコードを流用したため旧 viewer を GPL-3.0 にしたと説明した。旧 viewer から SDK に移した禁手・対称変換・VCF を追跡し、調査範囲では Rapfi からの流用を示す証拠を確認できなかった。調査を報告した後、利用者の指示を受け、現行の表示と非公開・個人利用の方針で Phase 4A を実装した。[現行 GPLv3 本文](https://www.gnu.org/licenses/gpl-3.0.html)、[既存の来歴台帳](licensing.md)

## クローズドソース配布の判定

2026-11-19 追監査。コード・依存関係は Phase 4A の `d6636439e98e91d9c8459b48a55cfd898ba64a20` と当時の作業ツリーを基準にした。Windows／ブラウザーの既存ビルドと個人PC移行用の 0.1.3 を個別に調査した。最終的な製品版、販売先の契約、出荷予定の成果物は未確定。

| 配布候補 | 現行で解決が必要な範囲 | クローズド配布に向けた優先対応 |
|---|---|---|
| `renju-core` 単体を組み込む Rust アプリ | 最小の候補。既定の通常ビルドの外部 crate は 0 件。ボトルネックは core 自身の GPL 表示と、旧 viewer から再利用した禁手・盤面・対称変換・連形の権利範囲 | 自作部分の権利と第三者由来をファイル単位で確定し、権利を持つ部分に商用向けの追加許諾を文書化する。第三者由来が残る箇所のみ許諾取得または独立実装する |
| SQLite 棋譜保存も含む Rust アプリ | `renju-storage` → `renju-record` → `renju-core`。SQLite／rusqlite は下記の条件で採用済み。`renju-record` の現行ビルドには SGF があり、SGF を呼び出さない運用で来歴の問題を解消したとは評価できない | core と record の許諾を先に整理し、SGF の許諾確認・独立実装、または製品ビルドから除外できる明示的な構成を選ぶ。配布候補を実際にビルドして確認する |
| ブラウザーの WASM／JS | `renju-wasm` が session・tactics・record・core を含む構成。React 版には SDK と UI の由来、React 等の通知不足もある。ユーザーの端末へ WASM／JS のコピーを渡す形態として評価する | tactics、SGF、UI の権利を確認し、必要機能だけで構成したビルドと通知を作る。ブラウザーで機能を隠しただけのビルドは、配布されるコード一覧で確認する |
| Windows デスクトップ／Steam | Tauri デモは session・tactics・record・core と Web フロントを利用。Windows 配布物では WebView2・MSVC・NSIS の条件を追加で確認。Steamworks SDK、DRM、EULA の適合性は採用構成で未審査 | 同梱する EXE、DLL、JS、WASM、ランタイム、第三者通知を候補ビルド単位で固定する。Steamworks SDK を採用する場合は Valve の公開ガイダンスと実際の契約を照合する。[Valve の配布ガイダンス](https://partner.steamgames.com/doc/sdk/uploading/distributing_opensource) |

GPLv3 の下でも販売は可能。今回の課題は、GPLv3 の条件が適用される組み合わせで対象ソースを受領者に提供せずに配布できるかどうか。権利者は自分が必要な権利を保有する範囲で、GPL 配布済みの版とは別の許諾を将来の製品に与えられる。著作権者を確定するまでは、旧 viewer が GPL になった理由だけを SDK 全体の追加許諾の根拠にしない。別クレート・別プロセスの構成では、結合方法、交換する情報、同梱の有無、実際の配布契約を確認する。[GPLv3 §§0、5–6、10](https://www.gnu.org/licenses/gpl-3.0.html)、[FSF の複数許諾・集積 FAQ](https://www.gnu.org/licenses/gpl-faq.en.html)

### 追跡した権利関係

| 優先範囲 | 追監査の根拠 | 残る確認 |
|---|---|---|
| core と通常 VCF／Threat | 下記の旧 viewer・Rapfi 照合に加え、現行 SDK の製品ソース履歴の author 表示は `nachirenju` のみ。旧 viewer の禁手・四追いは `1d06690`、VCF／Threat のファイルは `215a59a`。Rapfi の流用先として具体的に確認できた記録は旧 viewer の読み込み部分 | `nachirenju` の作者情報を根拠の一つに、初期コミットより前の参照元、共同貢献、移転または追加許諾を確認する。Rapfi との照合は当時参照した全バージョンを網羅していない |
| VCF 余詰 | `VCF` の `src/solver.rs` は初回 `b78050b` と更新 `ff7ca99` が `nachirenju`。初回は既存実装のバックアップとして導入 | 初回以前の作成者・参照元と、対象ソースを商用版へ使用できる許諾を確認。未確定なら成果物から除外、または仕様と独立した検証資料に基づき代替する |
| SGF | `YixinGUI` の `src-tauri/src/game/record.rs` は `d6deb16`、`record-viewer-core/src/lib.rs` は `7c95366` まで追跡。どちらも `nachirenju`。該当ツリーの Git HEAD の追跡ファイルにルートの許諾本文は見つからず。旧参照記録には GPL 表示のある RapfiGUI が登場する | RapfiGUI の GPL 表示を YixinGUI の具体的な SGF コードに適用できる証拠は未確認。SGF 構文部分の追加許諾または FF[4] 仕様ベースの代替を判断する。SDK と同梱する実棋譜 fixture の権利は別途確認する。[SGF FF[4]](https://www.red-bean.com/sgf/properties.html) |
| React 盤面 | `YixinGUI` の `src/Board.tsx` は `bc0e740`、`ankirenju` の `src/Board.tsx` は `b7606b0` まで追跡でき、どちらも `nachirenju`。該当ツリーの Git HEAD の追跡ファイルにルートの許諾本文は見つからず | SVG と入力処理の具体的な表現・実装の由来と、利用者が追加許諾できる範囲を確認する。YixinGUI の外部参照記録だけから盤面コードの派生関係は確定できない |

独立実装する箇所は公開規則・仕様から入力、出力、確認例を作り、旧 SDK とは入出力で比較する。日本の著作権法第10条3項が扱う解法と、複製・翻案の判断対象となる具体的なプログラム表現を区別する。候補配布国や契約が異なる場合は該当条件を別途確認する。[e-Gov 著作権法 第10条・第27条・第28条](https://laws.e-gov.go.jp/law/345AC0000000048)、[RIF 国際ルール](https://www.renju.net/rifrules/)

### 対象ターゲットで解決した Rust 依存

現行 `cargo metadata --locked --offline --format-version 1` の workspace 全体は 486 件（SDK 8、外部 478）。下表は `cargo tree --locked --offline -p <crate> --target <target> -e normal` と `-e normal,build` の `--prefix none --format '{p}|{l}'` 出力を重複除去した数。各ルート自身と、通常経路上の proc-macro を含み、dev-edge は除外。リンク最適化後のバイナリに入ったコードの確定には、対象ビルドの依存経路・リンク情報・生成コードを照合する。

| ルート・ターゲット | 通常経路 / ビルド経路込み | 追加の判断材料 |
|---|---:|---|
| `renju-core` / `x86_64-pc-windows-msvc`、既定 feature | 1 / 1 | `serde` を有効にすると通常経路は 8 件。`unicode-ident` の `AND Unicode-3.0` はビルド資材配布時に確認 |
| `renju-storage` / `x86_64-pc-windows-msvc` | 20 / 25 | 自作 SDK の GPL 表示の 3 crate と rusqlite／SQLite。第三者の GPL／AGPL／MPL 宣言は当該グラフで検出せず |
| `renju-wasm` / `wasm32-unknown-unknown` | 31 / 32 | 自作 SDK の GPL 表示の 5 crate。第三者の GPL／AGPL／MPL 宣言は当該グラフで検出せず |
| `renju-sdk-demo` / `x86_64-pc-windows-msvc` | 229 / 245 | MPL-2.0 は `cssparser` 0.37.0、`cssparser-macros` 0.7.1、`dtoa-short` 0.3.5、`selectors` 0.38.0、`option-ext` 0.2.0。前4件は `dom_query` → `tauri-utils` 側の経路に現れ、当該通常経路では proc-macro を経由。`option-ext` は `dirs-sys` → `dirs` → `tauri` の通常ランタイム経路にも現れる。実際に配布する MPL 対象のソースと取得案内を確認する。[MPL 2.0 §§3.1–3.3](https://www.mozilla.org/en-US/MPL/2.0/) |

MPL 2.0 §3.3 は、対象コードに関する条件を守りながら、別個のファイルを含む Larger Work を選択した条件で配布できると規定する。配布対象の MPL ファイルに対する変更があれば、そのソースも確認する。[MPL 2.0 §§1.7、1.10、3.1–3.3](https://www.mozilla.org/en-US/MPL/2.0/)

### 実ファイルとパッケージングの確認

| 確認対象 | 実際に確認したもの | 配布判定に残る項目 |
|---|---|---|
| Web `dist` | Vite の `write:false` ビルドで `generateBundle` の非空モジュールを取得。既存 `assets/index-CRsB4XuI.js` と SHA-256 が一致し、React 19.3.0、React DOM 19.3.0、Scheduler 0.28.0、Vite の modulepreload polyfill を確認。React 系3件は MIT、著作権表示は Meta Platforms, Inc. and affiliates。Vite core は MIT。対象 JS に `@license`、Meta の著作権表記および MIT 許諾文の先頭句がなく、`dist` 内にライセンス文書も見つからなかった | 出荷用 `dist` に該当する著作権表示・許諾文を含め、WASM と glue／Worker の上流通知も照合する。Vite は開発依存でもランタイム polyfill が生成物へ入る。手元の `dist` は別作業の UI 変更を含み、将来の出荷物は再確認する。[MIT 本文](https://opensource.org/license/mit) |
| npm／Cargo のソースパッケージ候補 | `npm pack --dry-run --offline --ignore-scripts` の workspace `@renju/sdk`／`@renju/ui` と `cargo package --locked --offline --allow-dirty --list` の core／record／storage／tactics を確認。どの一覧にもルート `LICENSE` が入らない。Cargo の core には Yixin 由来の603例と viewer 原版テスト、record には `yixin-export.sgf`、tactics には `tests/reference/` の上流原版が入る | 既定のパック対象は製品用に棚卸しが必要。実配布用の収録許可リスト、該当ライセンスと第三者通知、検証データの許諾を確認する。許諾のない検証資産は社内検証用として管理し、配布テストが必要なら出所確認済みの独立 fixture を用意する |
| 個人PC移行用 NSIS 0.1.3 | 既存 `releases/pc-transfer` の setup EXE を 7-Zip で一覧表示。`renju-sdk-demo.exe`、`uninstall.exe`、`licenses/LICENSE`、Microsoft WebView2 のオフラインインストーラー、NSIS の補助 DLL／画像と `nsis_tauri_utils.dll` を確認。独立した第三者通知ファイルは一覧に見つからない。設定では静的 VC runtime を選択 | setup 内部のアプリ EXE に埋め込まれた通知の有無、WebView2 の正確な版・同梱するバイナリの許諾、使用した MSVC の版と再配布条件、NSIS／Tauri plugin の上流リリースと通知を確定する。`LICENSE` は SDK の GPL 本文。個人PC移行用の内容で商用品を判定しない。[Microsoft WebView2 配布](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)、[MSVC 再配布](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files?view=msvc-170)、[NSIS License](https://nsis.sourceforge.io/License)、[Tauri NSIS plugin](https://github.com/tauri-apps/nsis-tauri-utils) |
| 個人PC移行用 Git bundle | `git bundle list-heads` では `master`／`HEAD` が `7572c83` を指し、作業チェックポイントの ref も1件含む | 個人用バックアップとして扱い、リリース用ソースの代わりに使用しない。ソース提供が必要な配布を選ぶ場合は、対象バイナリと対応する版、改変、ビルド手順と依存を確認した配布用アーカイブを用意する |

証拠の SHA-256 は `dist` の JS が `06622833f3385d5078df14f5b9a5378769284b43c75dc23d390c267b834d3119`、WASM が `ce0c7dc1802a13d983b334f995722d796445e3c00756a2ed7dfd88f62de58b60`、0.1.3 セットアップが `42adec31a0f139a87d3ec8caf2d41ad6a9580cb67d1365633dc36c34a033b273`、個人用 Git bundle が `55b583fc3b3b5ac1ef9efba022e1b116b3e5316427e5355a548ac08f47f42d90`。既存のセットアップは実行せず、外側のファイル一覧を取得した。

### 配布候補を作る順序

最初の MIT 版の候補に、盤面・禁手判定・着手／Undo・座標変換・盤面表示設定、通常 VCF、最短 VCF 探索、余詰の列挙を含める。旧 viewer 由来の探索コードと SDK 側の改修に加え、余詰の移植元 `VCF` の著作権と MIT 許諾の範囲を確認する。公開候補は盤面ルールと禁手判定を既存 core で処理し、配布対象の VCF コードを分離する。Threat、外部 VCT、棋譜・SGF・SQLite は候補外とする。[戦術 API と来歴](12-tactics.md)

1. 最初の製品で必要な機能を決める。盤面・禁手判定だけなら core 単体が最小の権利調査範囲。SQLite が必要なら core と record、WASM／Tauri の現行 SDK 全体を使う場合は tactics と UI も対象に含める。
2. 利用者が権利を持つコードは、対象ファイル・コミットと商用向け追加許諾の適用範囲を文書化する。第三者部分は許諾を取るか、成果物からの除外を検証するか、公開仕様から独立実装する。Rapfi／RenLib は今回の内製モジュールを置き換える目的で組み込まない。
3. 配布先・ターゲット・feature を固定し、出荷候補からファイル一覧、依存部品表、各通知、必要なソース提供方法を確定する。Steamworks SDK、DRM、EULA、外部エンジンを採用する場合はその成果物と契約を確認する。配布物のハッシュと監査結果を対応付ける。

## コード・データの来歴

表中の「GPLv3 の配布条件」は、適用される著作物を第三者へ配布する場合の表示・ライセンス保持、改変の表示、該当する結合作品の GPL 許諾、バイナリに対応するソースの提供、該当時の Installation Information を指す。条項と実際の配布物を対応させる。参照は [LICENSE §§4–6](https://www.gnu.org/licenses/gpl-3.0.html) と [FSF の結合・集積に関する FAQ](https://www.gnu.org/licenses/gpl-faq.en.html#MereAggregation)。

| コンポーネント | 表示・著作権者／由来 | 使用範囲・配布時の義務 | クローズド配布のリスク・要確認事項・対応 | 根拠 |
|---|---|---|---|---|
| `renju-core/src/forbidden.rs` | 旧 `renju_viewer/src/vcf/blackforbiddenmove.rs` の直接コピーを規則修正。旧 viewer は `GPL-3.0`。導入 `1d06690` の Git author は `nachirenju`。それ以前の由来と全権利者は未確認 | Rust の黒禁手・合法手判定。record/session/tactics と WASM/Tauri が利用。GPLv3 の配布条件 | 高。著作権の帰属と追加許諾を確認する。未確認箇所の代替は公開規則から独立に設計する | [Phase 1 来歴](06-phase1.md)、SDK 導入 `6c61f09`、旧原本 SHA-256 `17d3a65f1e7d351c4384ba82ea1c665bcf5e45ff261ee8e2e2d3cfba4c4c0e40` |
| `renju-core` の盤面・`symmetry.rs`・`patterns.rs` | 盤面・履歴は viewer の設計を参照。D4 式・旧ハッシュの LCG 定数を再利用。正式キーの pack 正規化は SDK の追加。連形は viewer の四・棒四の窓走査を参照して適合 | 局面検索、盤面表示、ルール処理の基礎。現行 GPLv3 の配布条件 | 高。式・定数とコード表現の由来、参照による翻案の範囲、追加許諾は未確認 | [Phase 1 来歴](06-phase1.md)、[連形](11-pattern-lines.md) |
| `renju-tactics/src/vcf` | viewer の通常 VCF／Threat を移植・翻案。余詰列挙の参照元 `VCF/src/solver.rs` は Git author `nachirenju` が確認できるが、プロジェクトの manifest に license なし。権利者と許諾は未確認 | session の Threat・通常 VCF・余詰。viewer 由来箇所には GPLv3 の配布条件。余詰は元の許諾を確認 | 高。通常探索と余詰の権利を個別に確認する。VCT と Quintet は SDK の依存に検出されなかった | [戦術 API と来歴](12-tactics.md)、[viewer 原本指紋](../crates/renju-tactics/tests/reference/provenance.json)、[余詰原本指紋](../crates/renju-tactics/tests/reference/creator-provenance.json)、SDK 導入 `9da46c7` |
| `renju-record` | 棋譜木、JSON、局面交換と検索は SDK 実装。SGF の sequence／分岐／エスケープは YixinGUI を参照。YixinGUI の明示許諾と参照範囲は未確認。参照ツリー `.reference-rapfigui` に GPLv3 本文の記録あり | `renju-core` に依存。JSON/SGF と研究棋譜の保存。現行 GPLv3 の配布条件 | 高。core の権利に加え、SGF の翻案範囲を確認する。代替が必要なら FF[4] 仕様と人工 fixture から設計する | [Phase 2](07-phase2.md)、[SGF FF[4]](https://www.red-bean.com/sgf/properties.html) |
| session、WASM、Tauri、`@renju/sdk`、`@renju/ui`、Demo | session と adapter／queue は SDK 実装。UI は YixinGUI の SVG と ankirenju の pointer／scroll 方針を参照。UI の個別来歴は未確認 | `session` を通じて core・record・tactics を利用。Rust バイナリ、WASM、配布 JS は現行 GPLv3 の対象範囲を確認。Windows インストーラーは WebView2・VC ランタイムの再配布条件を別途確認 | 高。バイナリ・WASM・npm の実配布物ごとに由来と義務を再確認する | [Phase 3 台帳](licensing.md)、[PC 移行](10-pc-transfer.md)、[画像関連](13-portable-workspace-images.md) |
| test fixture、原版コード、`audit/` | viewer 判定原版を保管。Yixin 由来の 603 例と SGF 実棋譜の著作権・データ利用許諾は未確認。`audit/` は別 manifest でローカルの renjudarabase／YixinGUI を参照 | 原版と fixture は検証用。`audit/` は製品 workspace から除外。ソース配布時は含める資産と個別条件を確認 | 高。差分検証用の旧 checkout と配布する検証資料の由来を記録。配布用の人工 fixture を用意する | [audit](../audit/README.md)、[603 例の出所](06-phase1.md)、[Phase 2](07-phase2.md) |
| RenLib、Rapfi、Stockfish | RenLib 作者サイトは freeware とソース提供を表示。個別再利用許諾は未確認。Rapfi の旧 viewer での LIB/DB 参照版は未確認。Rapfi の該当コードは台帳上 GPLv3-or-later。Stockfish は上流で GPLv3 表示 | SDK の実行依存、追跡ファイル、Git 履歴の調査では、各エンジン本体や LIB/DB codec の採用を確認できなかった。`audit/` の外部参照は上段のとおり | 将来の連携は対象バージョン、同梱物、IPC の結合度、上流のソース・通知義務を個別に評価する | [RenLib](https://renju.se/renlib/)、[Rapfi](https://github.com/dotb1ue/rapfi)、[Stockfish](https://github.com/official-stockfish/Stockfish)、[旧参照の台帳](licensing.md) |

旧 viewer の `1d06690` が `nachirenju` のコミットであることをローカル Git で再確認した。旧 viewer と SDK の `LICENSE` は同じ SHA-256 `5ee50173afbc279e763658cded74dfdf297dbffa5fec630ecfa488b269584966`。旧 viewer の禁手原本と `VCF` の探索原本の指紋は保存済み台帳と一致した。Git author と著作権者の一致、およびその人が全コードを単独で追加許諾できるかは未確認。保守作業での変更・削除を判断する前に、導入時の参照資料、共同著作者、第三者コード、権利譲渡と追加許諾の有無を確認する。

## 旧 viewer と Rapfi の照合

旧 viewer は `rust_renjulibviewer/renju_viewer` の `34f93292c10842892e03f273166fe8f4f1d2d36d`、比較先は `rapfi-master/rapfi-master/Rapfi` のローカル原本。同原本は展開物で、viewer が当時見た Rapfi の版は未確認。比較したのは導入時期、参照の明記、コードの構造、ハッシュ定数・用途、SDK の依存経路。

| 範囲 | 確認した証拠 | 判断 |
|---|---|---|
| LIB／DB | 旧 viewer の初回コミット `7a6e87a` と HEAD の `src/ui/dialogs.rs` は Rapfi の「読み込み部分」を参照したと明記。初回コミットに `src/io/parser.rs` と `writer.rs` が存在。Rapfi 側の `database/dbutils.cpp` には Renlib 木走査と `mc_14` の出所表示がある | 利用者申告を裏付ける。SDK の製品 workspace でこの parser／writer は検出されず。旧試行や監査専用ソース・外部入力は配布候補から外し、配布履歴・パッケージに含める範囲を確認する |
| 禁手判定・連形 | 旧 viewer は `1d06690` で `blackforbiddenmove.rs` と四追い `solver.rs` を追加。SDK の判定は盤面配列を使った線・完成点の走査。Rapfi の `game/board.cpp` の `checkForbiddenPoint` はセルのパターンキャッシュを使う | 黒禁手の再帰検証は公開 RIF 規則と対応する。調査範囲で Rapfi 由来を示す直接の証拠は見つからず。[RIF 国際ルール §3、§9.3](https://www.renju.net/rifrules/) |
| 対称変換・旧ハッシュ | `src/core/zobrist.rs` は `7a6e87a` と並行初期履歴 `00ecb6b` に存在。SDK と viewer の LCG 乗数は Rapfi `core/hash.h` の `LCHash` と共通だが、加算値は viewer が 1、Rapfi が 1442695040888963407。Rapfi の Zobrist 表は `core/hash.cpp` の別 PRNG。共通乗数は公開文献の Knuth MMIX 定数 | 定数の一致は確認。用途・生成方式に差があり、流用を裏付ける証拠は見つからず。初回スナップショット以前の由来は未確認。[Steele・Vigna の論文](https://onlinelibrary.wiley.com/doi/full/10.1002/spe.3030) |
| 通常 VCF・Threat・余詰 | `1d06690` で `solver.rs`、`215a59a` で `VCF.rs`／`VCFThreat.rs` が確認できる。旧 viewer の notices に Quintet の MIT 表示があり、利用箇所は VCT。Rapfi の `game/movegen.cpp` と `search/movepick.cpp` はパターンで生成した候補の段階的選択を使用。SDK の余詰には別の `VCF` 参照記録がある | 調査範囲で Rapfi 由来の識別子・参照・固有実装の流用証拠は見つからず。旧 viewer 側の研究用コード導入前の履歴と `VCF` の追加許諾は未確認 |

比較原本の SHA-256 は Rapfi `game/board.cpp` が `8ac9f0aea2e12861f3aacce775abe853ab8176845e857a7fac29ab2d9cb37b9b`、`core/hash.h` が `a245a08a513b62ac87f837955a65ed0cffd9c0d7a584942c505357c952691045`、`game/movegen.cpp` が `172c6634f825b070038d21156dad7b467a4510312fee1b135ba184f23eb8c7bb`、`search/movepick.cpp` が `009af814afd0dd0eb057df5cbc92b73a33986887bef028e310407d08c0ab9d24`。閲覧した旧 viewer のコード・履歴・ライセンスへの変更は加えていない。

著作権を保有する箇所は、第三者の権利を確認した上で、同じ実装に別の許諾を与える余地がある。これまでに GPL で受領したコピーに対する権利と、今後の版に付ける追加許諾は別に扱う。今回の作者説明はプロジェクトと Rapfi の関係についての記録で、SDK 全体のライセンス変更の指示は含まない。YixinGUI／ankirenju、`VCF`、実棋譜・原版 fixture は独立に確認する。確認できた自作箇所は書き直しの対象から外し、第三者由来が確認された箇所と由来不明箇所について許諾取得または独立実装を検討する。[FSF FAQ の複数許諾](https://www.gnu.org/licenses/gpl-faq.en.html#ReleaseUnderGPLAndNF)

## 依存関係と配布物

| 対象 | 調査結果 | 義務・推奨対応 |
|---|---|---|
| Rust の `Cargo.toml`／`Cargo.lock` | Phase 4A 前の `cargo metadata --locked --offline --format-version 1` の 480 パッケージのうち SDK 7 件は `GPL-3.0`、外部 473 件の名前・版・宣言は [既存一覧](portable-rust-dependencies.json) と一致。外部に GPL 単独または AGPL 宣言を検出せず。`serde`、`serde_json`、`wasm-bindgen`、Tauri 等に MIT／Apache-2.0 選択式あり | 配布ターゲットと feature を固定し、実際に含むコード・データとビルド限定依存を特定する。個別の著作権者、NOTICE、例外文書、申告外のファイルは一部未確認 |
| Rust の MPL-2.0 | `cssparser` 0.37.0／0.38.0 と `cssparser-macros` 0.7.1（manifest author Simon Sapin）、`dtoa-short` 0.3.5（Xidorn Quan）、`option-ext` 0.2.0（Simon Ochsenreither）、`selectors` 0.38.0／0.41.0（The Servo Project Developers）。Windows の Tauri 依存経路で `option-ext` と `cssparser` 0.37.0 を確認 | 対象ファイルと変更の source form を提供し、取得先と表示を案内。Exhibit B 等を確認。個別の著作権者全員、実バイナリへの収録と全 OS の対象は未確認。[MPL 2.0 §§3.1–3.4](https://www.mozilla.org/en-US/MPL/2.0/) |
| Rust の LGPL 選択肢 | `r-efi` 5.3.0／6.0.0 は `MIT OR Apache-2.0 OR LGPL-2.1-or-later`。該当パッケージの manifest では author 記載なし | 収録する場合は選択した許諾を明記し、実際の配布資料と版の本文を照合する。追加ファイルの個別条件、対象バイナリへの収録、全著作権者は未確認 |
| npm の `package.json`／`package-lock.json` | リンクを除いて SDK 4 件＋外部 92 件。外部は MIT 74、Apache-2.0 4、Apache-2.0 OR MIT 12、ISC 1（`picocolors`）、BSD-3-Clause 1（`source-map-js`）。62 件はローカル manifest がなく、lockfile 宣言を使用。React 19.3.0 は MIT。外部の GPL／AGPL／LGPL／MPL 宣言は検出せず | Web 配布 JS、デスクトップ同梱 JS、開発専用ツールの各成果物で実際の収録状況を確認する。全著作権者・同梱ファイルの個別許諾は未確認 |
| 監査専用 `audit/Cargo.lock` と `audit/record-core/Cargo.lock` | 本番 workspace から除外。ローカル絶対パスで外部コードを使用し、由来が確定していない。`encoding_rs` は台帳上 MIT／Apache-2.0 の選択と BSD-3-Clause の組み合わせ | 監査ソース自体を配布する場合は別途確認。監査依存の全ファイルと外部パスの権利者は未確認。[監査ハーネス](../audit/README.md) |
| submodule・vendor | `.gitmodules` と Git index mode `160000` を検査し、該当なし。製品用に追跡された vendor ディレクトリ、LIB／DB、EXE／DLL／WASM を検出せず。テスト用原版コピーは上表に記録 | Cargo registry／npm のソースやビルド生成物にも独自の通知があり得る。既存の成果物を調べた範囲は上の実ファイルの節を参照 |
| Phase 4A の SQLite | `rusqlite` 0.43.0 と `libsqlite3-sys` 0.40.0 は MIT（The rusqlite developers）。標準 SQLite 3.54.1 は著作者による public-domain dedication。Windows で C ソースから再現可能にビルドするため `bundled` を選択。 | 同梱する MIT 本文と copyright を保持。管轄上の public-domain の扱い、配布するバイナリの追加物は未確認。[rusqlite 0.43.0 の同梱条件](https://docs.rs/crate/rusqlite/0.43.0)、[SQLite の権利表示](https://www.sqlite.org/copyright.html) |

- MIT／ISC は必要な著作権表示・許諾文を保持する。BSD は選択した版の表示、条件、免責を保持し、3-Clause の推奨・宣伝制限も確認する。[MIT 本文](https://opensource.org/license/mit)、[BSD-3-Clause 本文](https://opensource.org/license/bsd-3-clause)
- Apache-2.0 はライセンス本文、該当する表示、変更の明示、上流に該当 `NOTICE` がある場合の告知、特許許諾と終了条項を確認する。`AND` は該当条件を併せて扱い、`OR` は使用する許諾を記録する。Unicode、Zlib、BSL、LLVM 例外等は版と原文を配布物単位で確認する。[Apache-2.0 §§3–4](https://www.apache.org/licenses/LICENSE-2.0.html)

### Phase 4A の依存差分と出所

`renju-storage` の SQLite スキーマ・移行・検索・テスト・ベンチマークは今回の独自実装。SQLite は `renju-storage` のみに追加し、既存 core、WASM、Tauri adapter の依存経路には追加しない。SQLite の crate 分離は依存範囲を限定するためのもので、`renju-record`／`renju-core` と組み合わせた配布の許諾は既存部分の確認が必要。旧 viewer、Rapfi、外部エンジン、LIB／DB 読み込みのソースを Phase 4A へ取り込んでいない。

| 追加された外部パッケージ | ライセンスと由来 | 用途と配布時の確認 |
|---|---|---|
| `rusqlite` 0.43.0、`libsqlite3-sys` 0.40.0 | MIT、The rusqlite developers | Rust API と C バインディング。既定 feature を外し `bundled` のみ指定。SQLCipher、OpenSSL、WASM 用バックエンドを有効化していない。バイナリに含む MIT 通知を確認 |
| `fallible-iterator` 0.3.0、`fallible-streaming-iterator` 0.1.9 | MIT／Apache-2.0、manifest author Steven Fackler | SQLite 行カーソルの推移依存。選択した許諾の本文と著作権表示を保持 |
| `vcpkg` 0.2.15 | MIT／Apache-2.0、manifest author Jim McGrath | sys crate のビルド依存。ソース・ビルドツールを同梱するなら選択した許諾の本文と表示を確認 |

`Cargo.lock` の既存外部依存の版は維持。Phase 4A 更新後の SHA-256 は `cf35b074f5f45d621319a3847c8885496ff2a01c1100b6a1f59de09701bc1e6b`。`serde_json` は既存版を使用し、保存した浮動小数点を正確に読み戻す `float_roundtrip` を `renju-storage` で有効化した。この機能による依存パッケージの追加はない。`tempfile` は既存版を試験・ベンチマーク専用で使用。manifest、registry の LICENSE ファイル、`sqlite3.h` の版、`cargo tree --locked --offline -p renju-storage -e features` を照合した。未確定の第三者コード・検証資産の対応は、上の来歴と [拡張ロードマップ](ROADMAP_EXTENSION.md) に記録している。

## 再現手順と判断

- `git status --short --branch`、`git log`、`git ls-files -s`、`git grep`、manifest・各 lockfile、原本 SHA-256 と導入ログを照合。ルートの `Cargo.lock` SHA-256 は `e27a09b62f3b0e6c256a73f712b530693ee83eb2049c5f91594f438124fd7dee`、`package-lock.json` は `db3cc9a3f7a7723622723d2691912fc2f7eb79d3ef4c90637dbea71ebf025da`。
- Rust は `cargo metadata --locked --offline --format-version 1` の `packages[].license`・`source` を採取。`cargo tree --locked --offline -p renju-sdk-demo --target x86_64-pc-windows-msvc -i option-ext` と `-i cssparser@0.37.0` で経路を確認。npm は lockfile の `packages` から `link: true` を除外し、各 `license` を読み、取得できるローカル manifest と照合した。
- 既存 Phase 4 の引継ぎは engine の結果と revision の連携、core 外の process／cancel／timeout を想定。個人向け拡張の再開と商用配布判断を記録する。[Phase 3 の引継ぎ](08-phase3.md)、[拡張ロードマップ](ROADMAP_EXTENSION.md)
