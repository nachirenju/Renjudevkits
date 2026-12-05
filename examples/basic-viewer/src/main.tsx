import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import {
  createWasmSdk,
  createTauriSdk,
  type RenjuSdk,
  type Snapshot,
  type RecordDto,
  type Point,
  type Cell,
  type ExportResult,
  type BoardAnnotations,
  PATTERN_KINDS,
  type PatternKind,
  type PatternReport,
  type AnalysisReport,
  type AnalysisKind,
  type Color,
  browserWorkspaceStorage,
  tauriWorkspaceStorage,
} from "@renju/sdk";
import {
  RenjuBoard,
  PATTERN_STYLES,
  type Interaction,
  type RenjuBoardProps,
  type CoordinateSide,
} from "@renju/ui";
import {
  createBoardImage,
  browserImageOutput,
  tauriImageOutput,
  type BoardImageFormat,
} from "@renju/ui/image";
import { PrimlaVct } from "./PrimlaVct";
import "./style.css";

const native = !!(globalThis as unknown as { __TAURI__?: unknown }).__TAURI__;
function App() {
  const [recordText, setRecordText] = useState("");
  const [showCoordinates, setShowCoordinates] = useState(true);
  const [coordinateSides, setCoordinateSides] = useState<CoordinateSide[]>([
    "bottom",
    "left",
  ]);
  const [liveRecord, setLiveRecord] = useState(false);
  const [textFormat, setTextFormat] = useState<"notation" | "sgf">("notation");
  const [sdk, setSdk] = useState<RenjuSdk>(),
    [snapshot, setSnapshot] = useState<Snapshot>(),
    [tree, setTree] = useState<RecordDto>(),
    [error, setError] = useState(""),
    [busy, setBusy] = useState(0),
    [retry, setRetry] = useState(0);
  const [mode, setMode] = useState<Interaction>("play"),
    [orientation, setOrientation] = useState(0),
    [cell, setCell] = useState<Cell>(1),
    [numbers, setNumbers] = useState(true),
    [forbidden, setForbidden] = useState(true),
    [boardColor, setBoardColor] = useState("#ffdc78"),
    [stoneScale, setStoneScale] = useState(0.43),
    [width, setWidth] = useState(640);
  const [comment, setComment] = useState(""),
    [legacy, setLegacy] = useState(false),
    [output, setOutput] = useState<ExportResult & { name: string }>(),
    [tool, setTool] = useState("marker"),
    [arrowStart, setArrowStart] = useState<Point>(),
    [marker, setMarker] = useState("A");
  const [patternKinds, setPatternKinds] = useState<PatternKind[]>([]);
  const [imageFormat, setImageFormat] = useState<BoardImageFormat>("png"),
    [imageSize, setImageSize] = useState(1024),
    [imageMessage, setImageMessage] = useState("");
  const [editing, setEditing] = useState({
    canUndo: false,
    canRedo: false,
    dirty: true,
  });
  const invoke = native ? (globalThis as any).__TAURI__.core.invoke : undefined;
  const imageOutput = native ? tauriImageOutput(invoke) : browserImageOutput();
  const storage = native
    ? tauriWorkspaceStorage(invoke)
    : browserWorkspaceStorage();
  useEffect(() => {
    if (sdk)
      void sdk
        .getEditingState()
        .then(setEditing)
        .catch((e) => setError(String(e)));
  }, [sdk, snapshot?.revision]);
  const [patternReport, setPatternReport] = useState<PatternReport>();
  const [analysis, setAnalysis] = useState<AnalysisReport>();
  const [analyzing, setAnalyzing] = useState(false),
    [analysisMessage, setAnalysisMessage] = useState("");
  const [depth, setDepth] = useState(15),
    [time, setTime] = useState(1000),
    [maxVariations, setMaxVariations] = useState(128);
  const [attacker, setAttacker] = useState("current"),
    [variation, setVariation] = useState(0),
    [replay, setReplay] = useState(225);
  useEffect(() => {
    sdk?.cancelAnalysis();
    setAnalysis(undefined);
    setAnalysisMessage("");
  }, [sdk, snapshot?.revision]);
  async function analyze(kind: AnalysisKind) {
    if (!sdk) return;
    setAnalyzing(true);
    setAnalysis(undefined);
    setAnalysisMessage("探索中…");
    try {
      const options = {
        maxDepth: depth,
        timeLimitMs: time,
        maxVariations,
        attacker: attacker === "current" ? undefined : (attacker as Color),
      };
      const result = await (kind === "vcf"
        ? sdk.findVcf(options)
        : kind === "threats"
          ? sdk.detectThreats(options)
          : sdk.findVcfVariations(options));
      setAnalysis(result);
      setVariation(0);
      setReplay(225);
      setAnalysisMessage(
        {
          found: "発見",
          notFound: "指定深さ内で未発見",
          incomplete: "深さ上限により未完了",
          timeout: "時間上限",
          cancelled: "中止",
          complete: "検出完了",
          partial: "一部の結果（時間・件数上限）",
        }[result.status],
      );
    } catch (e) {
      setAnalysisMessage(
        e instanceof DOMException && e.name === "AbortError"
          ? "中止"
          : String(e),
      );
    } finally {
      setAnalyzing(false);
    }
  }
  const patternsEnabled = patternKinds.length > 0;
  useEffect(() => {
    let active = true;
    if (!sdk || !snapshot || !patternsEnabled) return;
    void sdk
      .detectPatterns()
      .then((report) => {
        if (active) setPatternReport(report);
      })
      .catch((e) => {
        if (active) setError(String(e));
      });
    return () => {
      active = false;
    };
  }, [sdk, snapshot?.revision, patternsEnabled]);
  useEffect(() => {
    let active = true;
    let instance: RenjuSdk | undefined;
    let unsubscribe = () => {};
    (native ? createTauriSdk() : createWasmSdk())
      .then((s) => {
        instance = s;
        if (!active) {
          void s.dispose();
          return;
        }
        setSdk(s);
        unsubscribe = s.subscribe(setSnapshot);
        setError("");
      })
      .catch((e) => {
        if (active) setError(String(e));
      });
    return () => {
      active = false;
      unsubscribe();
      void instance?.dispose();
    };
  }, [retry]);
  useEffect(() => {
    if (!sdk || !snapshot) return;
    setComment(snapshot.annotations.comment);
    if (snapshot.mode === "record")
      void sdk
        .getRecordTree()
        .then(setTree)
        .catch((e) => setError(String(e)));
    else setTree(undefined);
  }, [sdk, snapshot?.revision]);
  async function run(work: () => Promise<unknown>) {
    setBusy((n) => n + 1);
    setError("");
    try {
      await work();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy((n) => n - 1);
    }
  }
  async function switchMode(next: Interaction) {
    if ((next === "setup" || next === "annotate") && snapshot?.mode === "game")
      await sdk!.convertToRecord();
    setMode(next);
    setArrowStart(undefined);
  }
  async function point(at: Point) {
    if (!sdk || !snapshot) return;
    if (mode === "setup") await sdk.setSetupStone(at, cell);
    else await sdk.play(at);
  }
  async function annotate(at: Point) {
    if (!sdk || !snapshot?.node_id)
      throw Error("注釈編集には研究棋譜を作成してください");
    const current = snapshot.annotations.sdkBoard as
      | BoardAnnotations
      | undefined;
    const overlays: BoardAnnotations = {
      markers: current?.markers ?? [],
      arrows: current?.arrows ?? [],
    };
    if (tool === "arrow") {
      if (!arrowStart) {
        setArrowStart(at);
        return;
      }
      overlays.arrows = [
        ...overlays.arrows,
        { from: arrowStart, to: at, color: null },
      ];
      setArrowStart(undefined);
    } else
      overlays.markers = [
        ...overlays.markers,
        { at, text: marker, color: null },
      ];
    await sdk.updateAnnotation(snapshot.node_id, {
      extensions: { sdkBoard: overlays },
    });
  }
  async function applyRecordText() {
    if (textFormat === "sgf")
      await sdk!.loadSgf(recordText, { legacy, mainlineEnd: true });
    else await sdk!.loadNotation(recordText);
    setMode("play");
  }
  useEffect(() => {
    if (!sdk || !liveRecord || !recordText.trim()) return;
    const timer = setTimeout(() => void run(applyRecordText), 300);
    return () => clearTimeout(timer);
  }, [sdk, liveRecord, recordText, textFormat, legacy]);
  async function open(file: File) {
    const text = await file.text();
    if (file.name.toLowerCase().endsWith(".json")) {
      const format = JSON.parse(text).format;
      if (format === "renju-position") {
        const p = JSON.parse(text);
        await sdk!.importPosition(text);
        setOrientation(p.orientation);
      } else if (format === "renju-workspace") await sdk!.restoreDocument(text);
      else await sdk!.loadJson(text);
    } else if (file.name.toLowerCase().endsWith(".sgf"))
      await sdk!.loadSgf(text, { legacy });
    else throw Error("JSONまたはSGFを選択してください");
    setMode("play");
    setOutput(undefined);
  }
  async function exportFile(kind: "json" | "sgf" | "standard") {
    const result =
      kind === "json"
        ? await sdk!.exportJson()
        : await sdk!.exportSgf(kind === "standard");
    setOutput({
      ...result,
      name:
        kind === "json"
          ? "record.json"
          : kind === "standard"
            ? "record-standard.sgf"
            : "record-sdk.sgf",
    });
  }
  function download() {
    if (!output) return;
    const url = URL.createObjectURL(
      new Blob([output.text], { type: "text/plain;charset=utf-8" }),
    );
    const a = document.createElement("a");
    a.href = url;
    a.download = output.name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  const boardProps: RenjuBoardProps | undefined =
    snapshot && sdk
      ? {
          snapshot,
          geometry: sdk.geometry,
          interaction: mode,
          orientation,
          size: width,
          theme: { board: boardColor, stoneScale },
          showCoordinates,
          coordinateSides,
          showNumbers: numbers,
          showForbidden: forbidden,
          patterns:
            patternReport?.revision === snapshot.revision
              ? patternReport.patterns
              : [],
          visiblePatternKinds: patternKinds,
          analysis,
          variationIndex: variation,
          replayLength: replay,
          onPointIntent: (at) => void run(() => point(at)),
          onBackIntent: () => void run(() => sdk.undo()),
          onAnnotationIntent: ({ at }) => void run(() => annotate(at)),
        }
      : undefined;
  function imageAction(copy: boolean) {
    if (!boardProps) return;
    const pending = createBoardImage(boardProps, {
      format: copy ? "png" : imageFormat,
      pixels: imageSize,
    });
    void run(async () => {
      if (copy) {
        await imageOutput.copy(pending);
        setImageMessage("盤面画像をクリップボードにコピーしました");
      } else {
        const image = await pending;
        const result = await imageOutput.save(image);
        setImageMessage(
          result === "saved"
            ? "盤面画像を保存しました"
            : result === "cancelled"
              ? "保存をキャンセルしました"
              : "盤面画像のダウンロードを開始しました",
        );
      }
    });
  }
  function nodes(id: string, depth = 0): React.ReactNode {
    const n = tree!.tree.nodes[id];
    return (
      <li key={id}>
        <button
          data-node={id}
          aria-current={snapshot?.node_id === id ? "step" : undefined}
          onClick={() => void run(() => sdk!.selectNode(id))}
        >
          {"　".repeat(Math.min(depth, 12))}
          {id}{" "}
          {n.action?.kind === "Move"
            ? `${n.action.value.stone} ${n.action.value.at}`
            : (n.action?.kind ?? "注釈")}{" "}
          {n.annotations.comment.slice(0, 30)}
        </button>
        {n.children.length > 0 && (
          <ul>{n.children.map((c) => nodes(c, depth + 1))}</ul>
        )}
      </li>
    );
  }
  return (
    <main>
      <header>
        <div>
          <p className="eyebrow">RENJU SDK · PHASE 3</p>
          <h1>盤面から、次のアプリへ。</h1>
          <p>共通のRustコアで動く、小さな棋譜研究サンプル。</p>
        </div>
        <span className="backend">
          {native ? "Tauri / Rust" : "Web / WASM"}
        </span>
      </header>
      {error && (
        <div role="alert">
          {error}{" "}
          {!sdk && (
            <button onClick={() => setRetry((n) => n + 1)}>
              初期化を再試行
            </button>
          )}
        </div>
      )}
      {!snapshot || !sdk ? (
        <p role="status">SDKを初期化しています…</p>
      ) : (
        <>
          <fieldset>
            <legend>棋譜テキスト</legend>
            <select
              aria-label="棋譜テキスト形式"
              value={textFormat}
              onChange={(e) =>
                setTextFormat(e.target.value === "sgf" ? "sgf" : "notation")
              }
            >
              <option value="notation">文字棋譜</option>
              <option value="sgf">SGF</option>
            </select>
            <textarea
              aria-label="棋譜テキスト"
              placeholder={
                textFormat === "notation"
                  ? "h8i9j10"
                  : "(;GM[4]SZ[15];B[hh];W[ig])"
              }
              value={recordText}
              onChange={(e) => setRecordText(e.target.value)}
            />
            <label>
              <input
                type="checkbox"
                checked={liveRecord}
                onChange={(e) => setLiveRecord(e.target.checked)}
              />
              入力を盤面に自動反映
            </label>
            <button
              disabled={liveRecord}
              onClick={() => void run(applyRecordText)}
            >
              棋譜テキストを反映
            </button>
          </fieldset>
          <section className="toolbar" aria-label="棋譜の入出力">
            <button onClick={() => void run(() => sdk.createGame())}>
              新規対局
            </button>
            <button onClick={() => void run(() => sdk.createRecord())}>
              新規研究棋譜
            </button>
            <button
              onClick={() =>
                void run(async () => {
                  await sdk.loadJson(await (await fetch("./demo.json")).text());
                  setMode("play");
                })
              }
            >
              研究例を開く
            </button>
            <label className="file">
              JSON / SGFを開く
              <input
                aria-label="棋譜ファイル"
                type="file"
                accept=".json,.sgf"
                onChange={(e) => {
                  const file = e.target.files?.[0];
                  if (file) void run(() => open(file));
                  e.target.value = "";
                }}
              />
            </label>
            <label>
              <input
                type="checkbox"
                checked={legacy}
                onChange={(e) => setLegacy(e.target.checked)}
              />
              旧viewer GM1互換
            </label>
            <button onClick={() => void run(() => exportFile("json"))}>
              JSON保存
            </button>
            <button onClick={() => void run(() => exportFile("sgf"))}>
              SDK拡張SGF保存
            </button>
            <button onClick={() => void run(() => exportFile("standard"))}>
              標準SGF保存
            </button>
          </section>
          <div className="layout">
            <section className="board-panel">
              <div className="state">
                <strong>
                  {snapshot.side === "Black" ? "● 黒番" : "○ 白番"}
                </strong>
                <span data-testid="status">
                  {typeof snapshot.status === "object" &&
                  snapshot.status !== null
                    ? `${snapshot.status.Win.winner === "Black" ? "黒" : "白"}の勝ち`
                    : snapshot.status === "DrawFullBoard"
                      ? "満盤引き分け"
                      : snapshot.status === null
                        ? "研究局面"
                        : "対局中"}
                </span>
                <span>
                  {snapshot.mode === "game" ? "対局" : "研究"} · revision{" "}
                  {snapshot.revision}
                  {snapshot.node_id !== null
                    ? ` · node ${snapshot.node_id}`
                    : ""}
                </span>
                <span role="status">{busy ? "処理中" : ""}</span>
              </div>
              <fieldset className="pattern-controls">
                <legend>現在の盤面の連形</legend>
                <div className="toolbar">
                  <button
                    onClick={() =>
                      void run(async () => {
                        await sdk.loadSgf(
                          await (await fetch("./patterns.sgf")).text(),
                        );
                        setPatternKinds([...PATTERN_KINDS]);
                      })
                    }
                  >
                    連形の例を開く
                  </button>
                  <button onClick={() => setPatternKinds([...PATTERN_KINDS])}>
                    すべて表示
                  </button>
                  <button onClick={() => setPatternKinds([])}>
                    すべて非表示
                  </button>
                </div>
                {PATTERN_KINDS.map((kind) => (
                  <label
                    key={kind}
                    style={{ color: PATTERN_STYLES[kind].color }}
                  >
                    <input
                      aria-label={`${PATTERN_STYLES[kind].label}を表示`}
                      type="checkbox"
                      checked={patternKinds.includes(kind)}
                      onChange={(e) =>
                        setPatternKinds((previous) =>
                          e.target.checked
                            ? [...previous, kind]
                            : previous.filter((k) => k !== kind),
                        )
                      }
                    />
                    {PATTERN_STYLES[kind].label}{" "}
                    <span>
                      {patternReport?.revision === snapshot.revision
                        ? patternReport.patterns.filter((p) => p.kind === kind)
                            .length
                        : "—"}
                    </span>
                  </label>
                ))}
                {patternsEnabled &&
                  patternReport?.revision !== snapshot.revision && (
                    <small role="status">連形を検出中…</small>
                  )}
              </fieldset>
              <fieldset className="tactics-controls">
                <legend>Threat・VCF探索（連珠）</legend>
                <div className="toolbar">
                  <button
                    onClick={() =>
                      void run(async () => {
                        await sdk.loadSgf(
                          await (await fetch("./vcf.sgf")).text(),
                        );
                      })
                    }
                  >
                    VCFの例を開く
                  </button>
                  <button
                    onClick={() =>
                      void run(async () => {
                        await sdk.loadSgf(
                          await (await fetch("./threats.sgf")).text(),
                        );
                      })
                    }
                  >
                    Threatの例を開く
                  </button>
                  <button
                    onClick={() =>
                      void run(async () => {
                        await sdk.loadSgf(
                          await (await fetch("./vcf-variations.sgf")).text(),
                        );
                      })
                    }
                  >
                    余詰の例を開く
                  </button>
                </div>
                <label>
                  攻め側
                  <select
                    aria-label="探索の攻め側"
                    value={attacker}
                    onChange={(e) => setAttacker(e.target.value)}
                  >
                    <option value="current">現在の手番</option>
                    <option value="Black">黒</option>
                    <option value="White">白</option>
                  </select>
                </label>
                <label>
                  最大深さ
                  <input
                    aria-label="探索深さ"
                    type="number"
                    min="1"
                    max="225"
                    value={depth}
                    onChange={(e) => setDepth(+e.target.value)}
                  />
                </label>
                <label>
                  時間(ms)
                  <input
                    aria-label="探索時間"
                    type="number"
                    min="1"
                    max="30000"
                    value={time}
                    onChange={(e) => setTime(+e.target.value)}
                  />
                </label>
                <label>
                  余詰の上限
                  <input
                    aria-label="余詰上限"
                    type="number"
                    min="1"
                    max="512"
                    value={maxVariations}
                    onChange={(e) => setMaxVariations(+e.target.value)}
                  />
                </label>
                <div className="toolbar">
                  <button
                    disabled={analyzing}
                    onClick={() => void analyze("threats")}
                  >
                    Threat検出
                  </button>
                  <button
                    disabled={analyzing}
                    onClick={() => void analyze("vcf")}
                  >
                    通常VCF探索
                  </button>
                  <button
                    disabled={analyzing}
                    onClick={() => void analyze("vcfVariations")}
                  >
                    VCF（余詰）探索
                  </button>
                  <button
                    disabled={!analyzing}
                    onClick={() => sdk.cancelAnalysis()}
                  >
                    探索を中止
                  </button>
                  <button onClick={() => setAnalysis(undefined)}>
                    探索表示を消す
                  </button>
                </div>
                <p role="status" data-testid="analysis-status">
                  {analysisMessage}
                </p>
                <small>
                  Threat:
                  四・活三を作らず、次の自分の手番にVCFがある点。相手の介入への勝利保証はありません。VCF手順は棒四などの勝ち形で終わる場合があります。
                </small>
                {analysis?.revision === snapshot.revision && (
                  <div>
                    <p>
                      {analysis.kind === "vcfVariations"
                        ? `VCF（余詰）: ${analysis.variations.length}手順`
                        : analysis.kind === "threats"
                          ? `Threat: ${analysis.threats.length}点`
                          : `通常VCF: ${analysis.pv.length}手`}
                    </p>
                    {analysis.kind === "vcfVariations" && (
                      <select
                        aria-label="余詰の手順"
                        value={variation}
                        onChange={(e) => {
                          setVariation(+e.target.value);
                          setReplay(225);
                        }}
                      >
                        {analysis.variations.map((p, i) => (
                          <option key={i} value={i}>
                            手順{i + 1}（{p.length}手）
                          </option>
                        ))}
                      </select>
                    )}
                    {analysis.kind !== "threats" && (
                      <label>
                        手順表示
                        <input
                          aria-label="VCF手順表示"
                          type="range"
                          min="0"
                          max={
                            (analysis.kind === "vcf"
                              ? analysis.pv
                              : (analysis.variations[variation] ?? [])
                            ).length
                          }
                          value={Math.min(
                            replay,
                            (analysis.kind === "vcf"
                              ? analysis.pv
                              : (analysis.variations[variation] ?? [])
                            ).length,
                          )}
                          onChange={(e) => setReplay(+e.target.value)}
                        />
                      </label>
                    )}
                  </div>
                )}
              </fieldset>
              {native && <PrimlaVct sdk={sdk} snapshot={snapshot} />}
              <RenjuBoard {...boardProps!} />
              <fieldset className="pattern-controls">
                <legend>盤面画像の出力</legend>
                <label>
                  形式
                  <select
                    aria-label="画像形式"
                    value={imageFormat}
                    onChange={(e) =>
                      setImageFormat(e.target.value as BoardImageFormat)
                    }
                  >
                    <option value="png">PNG</option>
                    <option value="svg">SVG</option>
                  </select>
                </label>
                <label>
                  サイズ
                  <select
                    aria-label="画像サイズ"
                    value={imageSize}
                    onChange={(e) => setImageSize(+e.target.value)}
                  >
                    {[640, 1024, 2048, 4096].map((n) => (
                      <option key={n} value={n}>
                        {n} px
                      </option>
                    ))}
                  </select>
                </label>
                <div className="toolbar">
                  <button onClick={() => imageAction(false)}>
                    画像を端末に保存
                  </button>
                  <button onClick={() => imageAction(true)}>
                    画像をクリップボードにコピー
                  </button>
                </div>
                <small>
                  表示中の向き・番号・注釈・連形・探索手順を出力。クリップボードはPNG画像です。
                </small>
                <p role="status">{imageMessage}</p>
              </fieldset>
              <fieldset className="pattern-controls">
                <legend>共通データと編集履歴</legend>
                <div className="toolbar">
                  <button
                    disabled={!editing.canUndo}
                    onClick={() => void run(() => sdk.editUndo())}
                  >
                    編集を取り消す
                  </button>
                  <button
                    disabled={!editing.canRedo}
                    onClick={() => void run(() => sdk.editRedo())}
                  >
                    編集をやり直す
                  </button>
                  <button
                    onClick={() =>
                      void run(async () => {
                        const result = await sdk.exportPosition(orientation);
                        setOutput({
                          text: result.text,
                          losses: [],
                          name: "position.json",
                        });
                      })
                    }
                  >
                    局面パッケージを書き出す
                  </button>
                  <button
                    onClick={() =>
                      void run(async () => {
                        const result = await sdk.captureDocument();
                        setOutput({
                          text: result.text,
                          losses: [],
                          name: "workspace.json",
                        });
                      })
                    }
                  >
                    作業バックアップを書き出す
                  </button>
                  <button
                    onClick={() =>
                      void run(async () => {
                        await sdk.saveWorkspace(storage, "basic-viewer");
                        setEditing(await sdk.getEditingState());
                      })
                    }
                  >
                    作業状態を端末保存
                  </button>
                  <button
                    onClick={() =>
                      void run(() => sdk.loadWorkspace(storage, "basic-viewer"))
                    }
                  >
                    前回の作業を復元
                  </button>
                </div>
                <small>
                  {editing.dirty
                    ? "現在の作業は端末保存後に変更されています"
                    : "現在の作業を端末保存済み"}
                </small>
              </fieldset>
              <div className="toolbar">
                <button
                  disabled={!snapshot.capabilities.undo}
                  onClick={() => void run(() => sdk.undo())}
                >
                  ← 戻る
                </button>
                <button
                  disabled={!snapshot.capabilities.redo}
                  onClick={() => void run(() => sdk.redo())}
                >
                  進む →
                </button>
                <button
                  onClick={() =>
                    setOrientation(sdk.geometry.compose[orientation][1])
                  }
                >
                  回転
                </button>
                <button
                  onClick={() =>
                    setOrientation(sdk.geometry.compose[orientation][4])
                  }
                >
                  反転
                </button>
                <label>
                  向き
                  <select
                    aria-label="向き"
                    value={orientation}
                    onChange={(e) => setOrientation(Number(e.target.value))}
                  >
                    {sdk.geometry.forward.map((_, i) => (
                      <option key={i} value={i}>
                        {i}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
              <details>
                <summary>表示設定</summary>
                <label>
                  <input
                    type="checkbox"
                    checked={showCoordinates}
                    onChange={(e) => setShowCoordinates(e.target.checked)}
                  />
                  座標を表示
                </label>
                <fieldset disabled={!showCoordinates}>
                  <legend>座標の位置</legend>
                  {(["top", "bottom", "left", "right"] as const).map((side) => (
                    <label key={side}>
                      <input
                        type="checkbox"
                        checked={coordinateSides.includes(side)}
                        onChange={(e) => {
                          const checked = e.target.checked;
                          setCoordinateSides((sides) =>
                            checked
                              ? [...sides, side]
                              : sides.filter((item) => item !== side),
                          );
                        }}
                      />
                      {
                        { top: "上", bottom: "下", left: "左", right: "右" }[
                          side
                        ]
                      }
                    </label>
                  ))}
                </fieldset>
                <label>
                  <input
                    type="checkbox"
                    checked={numbers}
                    onChange={(e) => setNumbers(e.target.checked)}
                  />
                  手順番号
                </label>
                <label>
                  <input
                    type="checkbox"
                    checked={forbidden}
                    onChange={(e) => setForbidden(e.target.checked)}
                  />
                  黒の禁手
                </label>
                <label>
                  盤色
                  <input
                    type="color"
                    value={boardColor}
                    onChange={(e) => setBoardColor(e.target.value)}
                  />
                </label>
                <label>
                  盤サイズ
                  <input
                    type="range"
                    min="280"
                    max="800"
                    value={width}
                    onChange={(e) => setWidth(Number(e.target.value))}
                  />
                </label>
                <label>
                  石サイズ
                  <input
                    type="range"
                    min=".2"
                    max=".48"
                    step=".01"
                    value={stoneScale}
                    onChange={(e) => setStoneScale(Number(e.target.value))}
                  />
                </label>
              </details>
              <p className="hint">
                対局から自由配置・注釈へ切り替えると、履歴を保った研究棋譜へ変換します。タップで入力。ドラッグはスクロール。矢印キーで交点移動、Enterで入力、Backspace／右クリックで戻る。座標はviewer基準（左下A1）。
              </p>
            </section>
            <aside>
              <section>
                <h2>編集と再生</h2>
                <label>
                  操作モード
                  <select
                    aria-label="操作モード"
                    value={mode}
                    onChange={(e) =>
                      void run(() => switchMode(e.target.value as Interaction))
                    }
                  >
                    <option value="readonly">閲覧専用</option>
                    <option value="play">通常着手</option>
                    <option value="setup">自由配置</option>
                    <option value="annotate">注釈</option>
                  </select>
                </label>
                {mode === "setup" && (
                  <label>
                    配置する石
                    <select
                      aria-label="配置する石"
                      value={cell}
                      onChange={(e) => setCell(Number(e.target.value) as Cell)}
                    >
                      <option value="1">黒</option>
                      <option value="2">白</option>
                      <option value="0">削除</option>
                    </select>
                  </label>
                )}
                {mode === "annotate" && (
                  <>
                    <label>
                      注釈ツール
                      <select
                        value={tool}
                        onChange={(e) => {
                          setTool(e.target.value);
                          setArrowStart(undefined);
                        }}
                      >
                        <option value="marker">ラベル</option>
                        <option value="arrow">矢印（始点→終点）</option>
                      </select>
                    </label>
                    <input
                      aria-label="ラベル"
                      value={marker}
                      onChange={(e) => setMarker(e.target.value)}
                    />
                    <p>{arrowStart ? `始点 ${arrowStart}：終点を選択` : ""}</p>
                  </>
                )}
                {snapshot.node_id !== null && (
                  <>
                    <div className="toolbar">
                      <button
                        onClick={() =>
                          void run(() =>
                            sdk.selectNode(snapshot.node_id!, false),
                          )
                        }
                      >
                        Structural再生
                      </button>
                      <button
                        onClick={() =>
                          void run(() =>
                            sdk.selectNode(snapshot.node_id!, true),
                          )
                        }
                      >
                        StrictGame検証
                      </button>
                    </div>
                    <label>
                      コメント
                      <textarea
                        aria-label="コメント"
                        value={comment}
                        onChange={(e) => setComment(e.target.value)}
                      />
                    </label>
                    <button
                      onClick={() =>
                        void run(() =>
                          sdk.updateAnnotation(snapshot.node_id!, { comment }),
                        )
                      }
                    >
                      コメント保存
                    </button>
                    <div className="toolbar">
                      <button
                        onClick={() =>
                          void run(() =>
                            sdk.appendVariation(snapshot.node_id!, null),
                          )
                        }
                      >
                        注釈ノード追加
                      </button>
                      <button
                        disabled={snapshot.node_id === tree?.tree.root}
                        onClick={() =>
                          void run(() => sdk.promoteMainline(snapshot.node_id!))
                        }
                      >
                        主変化にする
                      </button>
                      <button
                        disabled={snapshot.node_id === tree?.tree.root}
                        onClick={() =>
                          void run(() => sdk.removeVariation(snapshot.node_id!))
                        }
                      >
                        この変化を削除
                      </button>
                    </div>
                  </>
                )}
                {snapshot.diagnostics.length > 0 && (
                  <div className="diagnostics">
                    <strong>棋譜の診断</strong>
                    <ul>
                      {snapshot.diagnostics.map((d, i) => (
                        <li key={i}>
                          node {d.node}: {d.message}
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
              </section>
              {tree && (
                <section>
                  <h2>変化ツリー</h2>
                  <p className="hint">
                    同じノードから打つと、新しい分岐を追加します。先頭の子が主変化です。
                  </p>
                  <nav aria-label="変化ツリー">
                    <ul className="tree">{nodes(tree.tree.root)}</ul>
                  </nav>
                </section>
              )}
              <section>
                <h2>候補手・評価</h2>
                {snapshot.candidates.length ? (
                  snapshot.candidates.map((c, i) => (
                    <p key={i}>
                      {c.label ?? "候補"} {c.at.join(",")}{" "}
                      {c.evaluations.map((e, j) => (
                        <span key={j}>
                          {e.engine} / {e.perspective ?? "指定なし"} / {e.unit}{" "}
                          {e.raw ?? JSON.stringify(e.value)} depth{" "}
                          {e.depth ?? "—"}{" "}
                        </span>
                      ))}
                    </p>
                  ))
                ) : (
                  <p className="hint">
                    研究例には候補手・評価値・矢印を保存しています。エンジン接続は次のPhaseです。
                  </p>
                )}
              </section>
            </aside>
          </div>
          {output && (
            <section className="export" aria-label="保存内容の確認">
              <h2>{output.name} の保存確認</h2>
              <p>
                {output.losses.length
                  ? "次の情報はこの形式では保持されません。元ファイルは変更しません。"
                  : "保存時の情報損失はありません。"}
              </p>
              <ul data-testid="export-losses">
                {output.losses.map((l, i) => (
                  <li key={i}>
                    {l.field}: {l.reason}
                  </li>
                ))}
              </ul>
              <button onClick={download}>確認してダウンロード</button>
              <button onClick={() => setOutput(undefined)}>閉じる</button>
              <details>
                <summary>出力テキスト</summary>
                <pre>{output.text}</pre>
              </details>
            </section>
          )}
        </>
      )}
      <footer>
        Renju SDK · MIT
      </footer>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
