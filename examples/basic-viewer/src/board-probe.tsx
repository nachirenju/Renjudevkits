// Browser integration fixture. Not included in the production entry point.
import { useState } from "react";
import { createRoot } from "react-dom/client";
import {
  createWasmSdk,
  type Snapshot,
  type Point,
  type PatternLine,
} from "@renju/sdk";
import { RenjuBoard, type Interaction } from "@renju/ui";
const sdk = await createWasmSdk();
const secondSdk = await createWasmSdk();
const patternSdk = await createWasmSdk();
const patternSnapshot = await patternSdk.loadSgf(
  await (await fetch("/patterns.sgf")).text(),
);
const patternReport = await patternSdk.detectPatterns();
const snapshot = await sdk.play([3, 4]);
snapshot.candidates = [{ at: [9, 10], label: "A", evaluations: [] }];
snapshot.markers = [{ at: [1, 2], text: "M", color: null }];
snapshot.arrows = [{ from: [3, 4], to: [9, 10], color: null }];
snapshot.forbidden = [{ at: [6, 6], reason: "fixture" }];
const probe = {
  events: [] as { kind: string; at?: Point }[],
  snapshot,
  geometry: sdk.geometry,
  configure: (_o: number, _m: Interaction) => {},
  showSecond: () => {},
  showPatterns: () => {},
  patternReport,
};
(window as unknown as { probe: typeof probe }).probe = probe;
function Probe() {
  const [o, O] = useState(0),
    [mode, M] = useState<Interaction>("play");
  const [second, setSecond] = useState<Snapshot>();
  const [first, setFirst] = useState(snapshot),
    [patterns, setPatterns] = useState<PatternLine[]>([]);
  probe.showPatterns = () => {
    setFirst(patternSnapshot);
    setPatterns(patternReport.patterns);
  };
  probe.showSecond = () => {
    void secondSdk.getSnapshot().then(setSecond);
  };
  probe.configure = (o, m) => {
    O(o);
    M(m);
  };
  return (
    <>
      <div data-testid="first-board">
        <RenjuBoard
          snapshot={first}
          patterns={patterns}
          geometry={sdk.geometry}
          interaction={mode}
          orientation={o}
          size={640}
          onPointIntent={(at) => probe.events.push({ kind: "point", at })}
          onBackIntent={() => probe.events.push({ kind: "back" })}
          onAnnotationIntent={({ at }) =>
            probe.events.push({ kind: "annotation", at })
          }
        />
      </div>
      {second && (
        <div data-testid="second-board">
          <RenjuBoard
            snapshot={second}
            geometry={secondSdk.geometry}
            interaction="play"
            size={320}
            onPointIntent={(at) => {
              void secondSdk.play(at).then(setSecond);
            }}
          />
        </div>
      )}
    </>
  );
}
createRoot(document.getElementById("root")!).render(<Probe />);
