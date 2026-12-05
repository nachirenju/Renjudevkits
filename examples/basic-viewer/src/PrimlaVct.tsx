import { useEffect, useState } from "react";
import type { RenjuSdk, Snapshot, VctReport } from "@renju/sdk";

export function PrimlaVct({ sdk, snapshot }: { sdk: RenjuSdk; snapshot: Snapshot }) {
  const [available, setAvailable] = useState(false);
  const [seconds, setSeconds] = useState(5);
  const [running, setRunning] = useState(false);
  const [reply, setReply] = useState<{
    revision: string;
    result?: VctReport;
    error?: string;
  }>();
  useEffect(() => {
    let active = true;
    void sdk.isVctAvailable().then(
      (present) => {
        if (active) setAvailable(present);
      },
      () => {
        if (active) setAvailable(false);
      },
    );
    return () => {
      active = false;
    };
  }, [sdk]);

  if (!available || snapshot.position.rules !== "Renju") return null;

  async function solve() {
    setRunning(true);
    setReply(undefined);
    try {
      const result = await sdk.findVct({ timeLimitMs: seconds * 1000 });
      setReply({ revision: result.revision, result });
    } catch (error) {
      setReply({ revision: snapshot.revision, error: String(error) });
    } finally {
      setRunning(false);
    }
  }

  const current = reply?.revision === snapshot.revision ? reply : undefined;
  const result = current?.result;
  const line = result?.status === "Proven" ? result.mainLine : [];
  return (
    <fieldset className="pattern-controls">
      <legend>VCT探索（Primla）</legend>
      <label>
        制限時間{" "}
        <select
          value={seconds}
          disabled={running}
          onChange={(event) => setSeconds(Number(event.target.value))}
        >
          {[1, 5, 15, 30].map((value) => (
            <option key={value} value={value}>
              {value}秒
            </option>
          ))}
        </select>
      </label>{" "}
      <button
        type="button"
        onClick={() => void solve()}
        disabled={running || (snapshot.status !== null && snapshot.status !== "Continue")}
      >
        VCT探索
      </button>
      <div role="status">
        {running && "探索中…"}
        {current?.error}
        {result && (
          <p>
            {result.statusJa}（探索 {(result.stats.elapsedMs / 1000).toFixed(2)}秒）
            {result.verifyError && ` · ${result.verifyError}`}
          </p>
        )}
        {line.length > 0 && <p>読み筋 {line.map((move) => move.label).join(" → ")}</p>}
      </div>
    </fieldset>
  );
}
