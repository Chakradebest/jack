import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { engine, gigabytes } from "./engine";

export const EDITIONS = [
  { id: "full", model: "qwen3.5-9b", name: "Full", size: "7.4 GB", what: "The smartest answers. Best with a graphics card with 8 GB of memory or more." },
  { id: "light", model: "qwen3.5-4b", name: "Light", size: "4.2 GB", what: "Smaller and gentler on your computer. Makes more mistakes." },
];

type Progress = { what: string; done: number; total: number };

/** The first thing people see: one choice, then Jack fetches what it needs. */
export function SetupPage(props: { installing: boolean; onDone: () => void }) {
  const [progress, setProgress] = useState<Progress | null>(null);
  const [busy, setBusy] = useState(props.installing);
  const [problem, setProblem] = useState("");
  const [choice, setChoice] = useState("full");
  useEffect(() => {
    const listening = listen<Progress>("setup", (e) => setProgress(e.payload));
    return () => void listening.then((stop) => stop());
  }, []);

  async function start() {
    setBusy(true);
    setProblem("");
    try {
      await engine.setUp(choice);
      props.onDone();
    } catch (e) {
      setProblem(String(e));
    }
    setBusy(false);
    setProgress(null);
  }
  const share = progress ? Math.floor((progress.done / progress.total) * 100) : 0;
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-xl px-6 py-14">
        <h2 style={{ fontSize: 20 }}>Choose your Jack</h2>
        <p className="mt-2 text-soft">Jack thinks, listens and speaks on your own computer. It downloads its AI and voice once, and then works without internet.</p>
        <div role="radiogroup" aria-label="Version" className="mt-6 grid gap-2">
          {EDITIONS.map((e) => (
            <label key={e.id} className="edition">
              <input type="radio" name="edition" disabled={busy} checked={choice === e.id} onChange={() => setChoice(e.id)} />
              <span className="flex-1">
                <span className="font-semibold">{e.name}</span>
                <span className="block text-soft">{e.what}</span>
              </span>
              <span className="text-soft tabular-nums">{e.size}</span>
            </label>
          ))}
        </div>
        {busy ? (
          <div className="mt-6">
            <progress className="w-full" max={100} value={progress ? share : undefined} aria-label="Download" />
            <div className="mt-2 flex items-center gap-3">
              <p role="status" className="flex-1 text-soft">
                {progress ? `${share}%, ${(progress.done / 1e9).toFixed(2)} of ${gigabytes(progress.total)}: ${progress.what}` : "Starting"}
              </p>
              <button className="button" onClick={() => void engine.stopSetUp()}>Pause</button>
            </div>
          </div>
        ) : (
          <button className="button send mt-6" onClick={() => void start()}>Download and start</button>
        )}
        {problem && <p role="alert" className="mt-3">{problem}</p>}
      </div>
    </main>
  );
}
