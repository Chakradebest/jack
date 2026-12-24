import { listen } from "@tauri-apps/api/event";
import { Copy, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { engine, type ApprovalRequest, type Memory } from "./engine";

type Props = {
  online: boolean;
  attempt: (work: Promise<unknown>) => Promise<unknown>;
  onAsk: (request: ApprovalRequest) => void;
  changed: number;
};

export function MemoryPage({ online, attempt, onAsk, changed }: Props) {
  const [all, setAll] = useState<Memory[]>([]);
  const [fresh, setFresh] = useState("");
  const [search, setSearch] = useState("");
  const [copied, setCopied] = useState(false);

  const read = useCallback(() => attempt(engine.memories().then(setAll)), [attempt]);
  useEffect(() => void read(), [read, changed]);
  useEffect(() => {
    const said = listen("memory", read);
    return () => void said.then((stop) => stop());
  }, [read]);

  const shown = all.filter((m) => m.what.toLowerCase().includes(search.trim().toLowerCase()));
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-2xl px-6 py-7">
        <p className="max-w-[62ch] text-soft">
          Jack remembers only what you tell it to. Say “Hey Jack, remember that I edit vertical videos”, or write it here. It’s kept on this computer
          {online ? ", and sent along to your online AI when you ask something." : "."}
        </p>
        <form className="mt-4 flex gap-2" onSubmit={(e) => { e.preventDefault(); void attempt(engine.addMemory(fresh).then(() => { setFresh(""); return read(); })); }}>
          <input className="field" aria-label="Something to remember" placeholder="I’m new to Blender and learn best with short steps" maxLength={300} value={fresh} onChange={(e) => setFresh(e.target.value)} />
          <button className="button send" disabled={!fresh.trim()}>Remember</button>
        </form>

        {all.length > 0 && (
          <div className="mt-8 flex gap-2">
            <input type="search" className="field" aria-label="Search" placeholder="Search" value={search} onChange={(e) => setSearch(e.target.value)} />
            <button className="button" onClick={() => void attempt(navigator.clipboard.writeText(all.map((m) => `- ${m.what}`).join("\n")).then(() => { setCopied(true); setTimeout(() => setCopied(false), 1600); }))}>
              <Copy /> {copied ? "Copied" : "Copy all"}
            </button>
            <button className="button text-stop" onClick={() => void attempt(engine.requestForget(null).then(onAsk))}>Forget everything</button>
          </div>
        )}
        <ul className="mt-3">
          {shown.map((m) => (
            <li key={m.id} className="flex items-center gap-2 border-b border-line py-1.5">
              <input className="quiet min-w-0 flex-1" aria-label="Change this memory" defaultValue={m.what} key={m.what} maxLength={300}
                onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                onBlur={(e) => e.target.value.trim() !== m.what && void attempt(engine.changeMemory(m.id, e.target.value)).then(read)} />
              <button className="icon" aria-label={`Forget: ${m.what}`} title="Forget this" onClick={() => void attempt(engine.requestForget(m.id).then(onAsk))}><Trash2 /></button>
            </li>
          ))}
        </ul>
        {all.length > 0 && shown.length === 0 && <p className="mt-3 text-soft">Nothing found.</p>}
      </div>
    </main>
  );
}
