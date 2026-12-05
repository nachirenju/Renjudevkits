import {
  useId,
  useMemo,
  useRef,
  useState,
  type PointerEvent,
  type KeyboardEvent,
} from "react";
import {
  validateGeometry,
  validateSnapshot,
  validatePatternReport,
  validateAnalysisReport,
  type AnalysisReport,
  type Point,
  type Snapshot,
  type Geometry,
  type Marker,
  type Arrow,
  type Candidate,
  type PatternKind,
  type PatternLine,
} from "@renju/sdk";
export const PATTERN_STYLES: Record<
  PatternKind,
  { label: string; color: string; dash?: string }
> = {
  five: { label: "五連", color: "#7c3aed" },
  straightFour: { label: "棒四", color: "#dc2626", dash: "16 4" },
  four: { label: "四", color: "#b45309", dash: "10 5" },
  openThree: { label: "活三", color: "#2563eb", dash: "5 4" },
  two: { label: "二連", color: "#047857", dash: "2 5" },
};
export type Interaction = "readonly" | "play" | "setup" | "annotate";
export type CoordinateSide = "top" | "bottom" | "left" | "right";
export interface BoardTheme {
  board?: string;
  grid?: string;
  black?: string;
  white?: string;
  accent?: string;
  stoneScale?: number;
  stoneShading?: boolean;
}
export interface RenjuBoardProps {
  snapshot: Snapshot;
  geometry: Geometry;
  interaction: Interaction;
  orientation?: number;
  size?: number | string;
  theme?: BoardTheme;
  showNumbers?: boolean;
  showCoordinates?: boolean;
  coordinateSides?: readonly CoordinateSide[];
  showForbidden?: boolean;
  candidates?: readonly Candidate[];
  markers?: readonly Marker[];
  arrows?: readonly Arrow[];
  patterns?: readonly PatternLine[];
  visiblePatternKinds?: readonly PatternKind[];
  patternColors?: Partial<Record<PatternKind, string>>;
  analysis?: AnalysisReport;
  variationIndex?: number;
  replayLength?: number;
  onPointIntent?: (at: Point) => void;
  onBackIntent?: () => void;
  onAnnotationIntent?: (intent: { kind: "point"; at: Point }) => void;
}
const size = 640,
  pad = 48,
  step = (size - 2 * pad) / 14;
/** Rendering/input only. Geometry tables and rule results come from Rust. */
export function RenjuBoard({
  snapshot,
  geometry,
  interaction,
  orientation = 0,
  size: width = "100%",
  theme = {},
  showNumbers = true,
  showCoordinates = true,
  coordinateSides = ["bottom", "left"],
  showForbidden = true,
  candidates = snapshot.candidates,
  markers = snapshot.markers,
  arrows = snapshot.arrows,
  patterns = [],
  visiblePatternKinds,
  patternColors = {},
  analysis,
  variationIndex = 0,
  replayLength = 225,
  onPointIntent,
  onBackIntent,
  onAnnotationIntent,
}: RenjuBoardProps) {
  validateSnapshot(snapshot);
  validatePatternReport({ revision: snapshot.revision, patterns });
  if (analysis) validateAnalysisReport(analysis);
  const currentAnalysis =
    analysis?.revision === snapshot.revision ? analysis : undefined;
  const preview =
    currentAnalysis?.kind === "vcfVariations"
      ? (currentAnalysis.variations[variationIndex] ?? [])
      : (currentAnalysis?.pv ?? []);
  useMemo(() => validateGeometry(geometry), [geometry]);
  if (!Number.isInteger(orientation) || orientation < 0 || orientation > 7)
    throw new Error("invalid orientation");
  if (
    theme.stoneScale !== undefined &&
    (!Number.isFinite(theme.stoneScale) ||
      theme.stoneScale < 0.2 ||
      theme.stoneScale > 0.48)
  )
    throw new Error("invalid stone scale");
  const id = useId().replace(/:/g, "");
  const shadeBlack = theme.stoneShading !== false && theme.black === undefined;
  const shadeWhite = theme.stoneShading !== false && theme.white === undefined;
  const svg = useRef<SVGSVGElement>(null);
  const groups = useRef<(SVGGElement | null)[]>([]);
  const pointer = useRef<{
    id: number;
    x: number;
    y: number;
    cancelled: boolean;
  } | null>(null);
  const [active, setActive] = useState(112);
  const readonly = interaction === "readonly";
  const color = theme.grid ?? "#28251b",
    background = theme.board ?? "#ffdc78",
    accent = theme.accent ?? "#ae2012";
  const point = (at: Point) => {
    const i = geometry.forward[orientation][at[1] * 15 + at[0]];
    return { x: pad + (i % 15) * step, y: pad + Math.floor(i / 15) * step };
  };
  const label = (at: Point) => String.fromCharCode(65 + at[0]) + (15 - at[1]);
  const numbers = new Map(
    snapshot.move_numbers.map((n) => [n.at[1] * 15 + n.at[0], n.number]),
  );
  const intent = (at: Point) => {
    if (readonly) return;
    if (interaction === "annotate") onAnnotationIntent?.({ kind: "point", at });
    else onPointIntent?.(at);
  };
  const down = (e: PointerEvent<SVGSVGElement>) => {
    if (readonly || e.button !== 0) return;
    if (pointer.current && pointer.current.id !== e.pointerId) {
      pointer.current.cancelled = true;
      return;
    }
    pointer.current = {
      id: e.pointerId,
      x: e.clientX,
      y: e.clientY,
      cancelled: false,
    };
  };
  const move = (e: PointerEvent<SVGSVGElement>) => {
    const p = pointer.current;
    if (
      p &&
      p.id === e.pointerId &&
      Math.hypot(e.clientX - p.x, e.clientY - p.y) > 8
    )
      p.cancelled = true;
  };
  const up = (e: PointerEvent<SVGSVGElement>) => {
    const start = pointer.current;
    pointer.current = null;
    if (
      readonly ||
      !start ||
      start.id !== e.pointerId ||
      start.cancelled ||
      Math.hypot(e.clientX - start.x, e.clientY - start.y) > 8
    )
      return;
    const matrix = svg.current?.getScreenCTM();
    if (!matrix) return;
    const v = new DOMPoint(e.clientX, e.clientY).matrixTransform(
      matrix.inverse(),
    );
    if (
      v.x < pad - step / 2 ||
      v.x > size - pad + step / 2 ||
      v.y < pad - step / 2 ||
      v.y > size - pad + step / 2
    )
      return;
    const x = Math.round((v.x - pad) / step),
      y = Math.round((v.y - pad) / step);
    if (x < 0 || y < 0 || x > 14 || y > 14) return;
    const original = geometry.inverse[orientation][y * 15 + x];
    intent([original % 15, Math.floor(original / 15)]);
  };
  const key = (e: KeyboardEvent<SVGGElement>, at: Point, display: number) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      intent(at);
      return;
    }
    const offset = {
      ArrowLeft: -1,
      ArrowRight: 1,
      ArrowUp: -15,
      ArrowDown: 15,
    }[e.key];
    if (offset !== undefined) {
      e.preventDefault();
      let next = display + offset;
      if (
        next < 0 ||
        next >= 225 ||
        (offset === 1 && display % 15 === 14) ||
        (offset === -1 && display % 15 === 0)
      )
        return;
      setActive(next);
      groups.current[next]?.focus();
    } else if (e.key === "Backspace" && !readonly) {
      e.preventDefault();
      onBackIntent?.();
    }
  };
  const axis = (i: number, bottom: boolean) => {
    const row = bottom ? 14 : i,
      col = bottom ? i : 0,
      origin = geometry.inverse[orientation][row * 15 + col],
      next =
        geometry.inverse[orientation][
          bottom ? 14 * 15 + Math.min(i + 1, 14) : Math.min(i + 1, 14) * 15
        ],
      other =
        geometry.inverse[orientation][
          bottom ? 14 * 15 + Math.max(i - 1, 0) : Math.max(i - 1, 0) * 15
        ];
    const x = origin % 15,
      y = Math.floor(origin / 15);
    return next % 15 !== other % 15
      ? String.fromCharCode(65 + x)
      : String(15 - y);
  };
  return (
    <svg
      ref={svg}
      viewBox="0 0 640 640"
      style={{
        width: width,
        maxWidth: "100%",
        aspectRatio: "1",
        display: "block",
        touchAction: "pan-y",
      }}
      role="grid"
      aria-label={`連珠盤 15×15 ${interaction}`}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={() => {
        pointer.current = null;
      }}
      onPointerLeave={() => {
        pointer.current = null;
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        if (!readonly) onBackIntent?.();
      }}
    >
      <defs>
        {shadeBlack && (
          <radialGradient
            id={`${id}-black-stone`}
            cx="36%"
            cy="33%"
            r="76%"
            fx="31%"
            fy="28%"
          >
            <stop offset="0" stopColor="#68717c" />
            <stop offset="0.36" stopColor="#293038" />
            <stop offset="1" stopColor="#080a0d" />
          </radialGradient>
        )}
        {shadeWhite && (
          <radialGradient
            id={`${id}-white-stone`}
            cx="36%"
            cy="33%"
            r="81%"
            fx="31%"
            fy="28%"
          >
            <stop offset="0" stopColor="#ffffff" />
            <stop offset="0.56" stopColor="#f3efe3" />
            <stop offset="1" stopColor="#beb9aa" />
          </radialGradient>
        )}
        {(shadeBlack || shadeWhite) && (
          <filter
            id={`${id}-stone-shadow`}
            x="-25%"
            y="-25%"
            width="160%"
            height="165%"
            colorInterpolationFilters="sRGB"
          >
            <feDropShadow
              dx="1.5"
              dy="2.5"
              stdDeviation="1.7"
              floodOpacity="0.34"
            />
          </filter>
        )}
        <marker
          id={`${id}-tip`}
          markerWidth="7"
          markerHeight="7"
          refX="6"
          refY="3"
          orient="auto"
        >
          <path d="M0,0 L6,3 L0,6 Z" fill="context-stroke" />
        </marker>
      </defs>
      <rect width="640" height="640" rx="10" fill={background} />
      {Array.from({ length: 15 }, (_, i) => (
        <g key={i} stroke={color} strokeWidth="1.2">
          <line
            x1={pad + i * step}
            x2={pad + i * step}
            y1={pad}
            y2={size - pad}
          />
          <line
            x1={pad}
            x2={size - pad}
            y1={pad + i * step}
            y2={pad + i * step}
          />
        </g>
      ))}
      <g
        data-board-star-points=""
        fill={color}
        pointerEvents="none"
        aria-hidden="true"
      >
        {[
          [3, 3],
          [11, 3],
          [7, 7],
          [3, 11],
          [11, 11],
        ].map(([x, y]) => (
          <circle
            key={`${x},${y}`}
            cx={pad + x * step}
            cy={pad + y * step}
            r="3.5"
          />
        ))}
      </g>
      {showCoordinates &&
        [...new Set(coordinateSides)].map((side) => {
          const horizontal = side === "top" || side === "bottom";
          return (
            <g
              key={side}
              data-coordinate-side={side}
              fill={color}
              fontSize="15"
              textAnchor="middle"
            >
              {Array.from({ length: 15 }, (_, i) => (
                <text
                  key={i}
                  x={horizontal ? pad + i * step : side === "left" ? 22 : 618}
                  y={
                    horizontal
                      ? side === "top"
                        ? 26
                        : 622
                      : pad + i * step + 5
                  }
                >
                  {axis(i, horizontal)}
                </text>
              ))}
            </g>
          );
        })}
      <g pointerEvents="none" data-testid="pattern-lines">
        {patterns
          .filter(
            (p) => !visiblePatternKinds || visiblePatternKinds.includes(p.kind),
          )
          .map((p, i) => {
            const from = point(p.stones[0]),
              to = point(p.stones[p.stones.length - 1]),
              style = PATTERN_STYLES[p.kind],
              stroke = patternColors[p.kind] ?? style.color;
            const length = Math.hypot(to.x - from.x, to.y - from.y),
              diameter = step * 1.12;
            const description = `${p.stone === "Black" ? "黒" : "白"} ${style.label} ${p.stones.map(label).join("・")} 延長点 ${p.extensions.map(label).join("・") || "なし"}`;
            return (
              <g
                key={i}
                data-pattern={p.kind}
                data-pattern-stone={p.stone}
                role="img"
                aria-label={description}
              >
                <title>{description}</title>
                <line
                  data-pattern-halo
                  x1={from.x}
                  y1={from.y}
                  x2={to.x}
                  y2={to.y}
                  stroke={stroke}
                  strokeWidth={step * 1.12}
                  strokeLinecap="round"
                  opacity=".23"
                />
                <rect
                  data-pattern-outline
                  x={-diameter / 2}
                  y={-diameter / 2}
                  width={length + diameter}
                  height={diameter}
                  rx={diameter / 2}
                  transform={`translate(${from.x} ${from.y}) rotate(${(Math.atan2(to.y - from.y, to.x - from.x) * 180) / Math.PI})`}
                  fill="none"
                  stroke={stroke}
                  strokeWidth="2.5"
                  strokeDasharray={style.dash}
                />
                <line
                  data-pattern-axis
                  x1={from.x}
                  y1={from.y}
                  x2={to.x}
                  y2={to.y}
                  stroke={stroke}
                  strokeWidth="3"
                  strokeLinecap="round"
                  strokeDasharray={style.dash}
                />
              </g>
            );
          })}
      </g>
      <g pointerEvents="none" data-testid="tactics-overlay">
        {currentAnalysis?.threats.map((at, i) => {
          const p = point(at);
          return (
            <g
              key={`t${i}`}
              data-threat={at.join(",")}
              role="img"
              aria-label={`Threat ${label(at)}`}
            >
              <circle
                cx={p.x}
                cy={p.y}
                r={step * 0.32}
                fill="#fff3df"
                stroke="#c45b00"
                strokeWidth="2"
              />
              <text
                x={p.x}
                y={p.y + 6}
                textAnchor="middle"
                fill="#a44500"
                fontSize="18"
              >
                T
              </text>
            </g>
          );
        })}
        {preview.slice(0, Math.max(0, replayLength)).map((m, i) => {
          const p = point(m.at);
          return (
            <g
              key={`v${i}`}
              data-vcf-move={m.at.join(",")}
              role="img"
              aria-label={`VCF ${i + 1} ${label(m.at)}`}
            >
              <circle
                cx={p.x}
                cy={p.y}
                r={step * 0.42}
                fill={m.stone === "Black" ? "#222" : "#fff"}
                fillOpacity=".8"
                stroke="#2563eb"
                strokeWidth="2"
                strokeDasharray="3 2"
              />
              <text
                x={p.x}
                y={p.y + 5}
                textAnchor="middle"
                fill={m.stone === "Black" ? "#fff" : "#222"}
                fontSize="15"
              >
                {i + 1}
              </text>
            </g>
          );
        })}
      </g>
      {snapshot.cells.map((cell, i) => {
        const at: Point = [i % 15, Math.floor(i / 15)],
          pos = point(at),
          display = geometry.forward[orientation][i],
          last =
            snapshot.last_move?.[0] === at[0] &&
            snapshot.last_move?.[1] === at[1];
        return (
          <g
            key={i}
            ref={(el) => {
              groups.current[display] = el;
            }}
            role="gridcell"
            data-at={`${at[0]},${at[1]}`}
            aria-label={`${label(at)} ${cell === 1 ? "黒石" : cell === 2 ? "白石" : "空点"}${last ? " 最終着手" : ""}`}
            tabIndex={active === display ? 0 : -1}
            onFocus={() => setActive(display)}
            onKeyDown={(e) => key(e, at, display)}
          >
            <rect
              x={pos.x - step / 2}
              y={pos.y - step / 2}
              width={step}
              height={step}
              fill="transparent"
            />
            {cell !== 0 && (
              <>
                <circle
                  data-stone={i}
                  cx={pos.x}
                  cy={pos.y}
                  r={step * (theme.stoneScale ?? 0.43)}
                  fill={
                    cell === 1
                      ? (theme.black ??
                        (shadeBlack ? `url(#${id}-black-stone)` : "#181c20"))
                      : (theme.white ??
                        (shadeWhite ? `url(#${id}-white-stone)` : "#fffdf5"))
                  }
                  filter={
                    (cell === 1 ? shadeBlack : shadeWhite)
                      ? `url(#${id}-stone-shadow)`
                      : undefined
                  }
                  stroke={cell === 1 ? "#000" : shadeWhite ? "#8b8779" : "#555"}
                  strokeWidth={cell === 2 && !shadeWhite ? 2 : 1}
                />
                {showNumbers && numbers.has(i) && (
                  <text
                    x={pos.x}
                    y={pos.y + 5}
                    textAnchor="middle"
                    fontSize="15"
                    fontWeight={last ? "800" : "500"}
                    fill={cell === 1 ? "white" : "black"}
                  >
                    {numbers.get(i)}
                  </text>
                )}
                {last && (
                  <rect
                    data-last-move
                    x={pos.x - 5}
                    y={pos.y - 5}
                    width="10"
                    height="10"
                    fill="none"
                    stroke={accent}
                    strokeWidth="2"
                    pointerEvents="none"
                  />
                )}
              </>
            )}
          </g>
        );
      })}
      <g pointerEvents="none">
        {showForbidden &&
          snapshot.forbidden.map((f) => {
            const p = point(f.at);
            return (
              <g key={`${f.at}`} data-forbidden={`${f.at}`}>
                <title>
                  {label(f.at)} 黒の禁手 {f.reason}
                </title>
                <path
                  d={`M${p.x - 6},${p.y - 6}l12,12m0,-12l-12,12`}
                  stroke={accent}
                  strokeWidth="2.5"
                />
              </g>
            );
          })}
        {candidates.map((c, i) => {
          const p = point(c.at);
          const score = c.evaluations[0];
          return (
            <g key={i} data-candidate={`${c.at}`}>
              <title>
                {label(c.at)} 候補 {score?.engine}{" "}
                {score?.raw ?? JSON.stringify(score?.value ?? "")} {score?.unit}
              </title>
              <circle
                cx={p.x}
                cy={p.y}
                r={step * 0.46}
                fill="#dceef9"
                stroke="#145a78"
                strokeWidth="2"
                strokeDasharray="4 2"
              />
              <text
                x={p.x}
                y={p.y - 1}
                textAnchor="middle"
                fontSize="11"
                fill="#123c50"
              >
                {c.label ?? "候補"}
              </text>
              <text
                x={p.x}
                y={p.y + 12}
                textAnchor="middle"
                fontSize="10"
                fill="#123c50"
              >
                {score?.raw ?? (score ? JSON.stringify(score.value) : "")}
              </text>
            </g>
          );
        })}
        {markers.map((m, i) => {
          const p = point(m.at);
          return (
            <g key={i} data-marker={`${m.at}`}>
              <rect
                x={p.x - 13}
                y={p.y - 12}
                width="26"
                height="24"
                rx="3"
                fill="#fff9e8"
                stroke={m.color ?? "#704000"}
                strokeWidth="2"
              />
              <text
                x={p.x}
                y={p.y + 5}
                textAnchor="middle"
                fill={m.color ?? "#704000"}
                fontSize="15"
              >
                {m.text}
              </text>
            </g>
          );
        })}
        {arrows.map((a, i) => {
          const f = point(a.from),
            t = point(a.to);
          return (
            <g key={i}>
              <title>
                {label(a.from)}から{label(a.to)}への矢印
              </title>
              <line
                data-arrow={`${a.from}:${a.to}`}
                x1={f.x}
                y1={f.y}
                x2={t.x}
                y2={t.y}
                stroke={a.color ?? accent}
                opacity=".8"
                strokeWidth="3"
                markerEnd={`url(#${id}-tip)`}
              />
            </g>
          );
        })}
      </g>
    </svg>
  );
}
