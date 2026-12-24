import { AppWindow, RefreshCw, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { engine, type Preview, type WindowInfo } from "./engine";

/** The left side: choose a window to show Jack, and see exactly what it will see. */
export function LookPane(props: {
  preview: Preview | null;
  busy: boolean;
  onPreview: (preview: Preview | null) => void;
  attempt: (work: Promise<unknown>) => Promise<unknown>;
}) {
  const { preview, busy, onPreview, attempt } = props;
  const [windows, setWindows] = useState<WindowInfo[] | null>(null);
  const [taking, setTaking] = useState(false);

  const load = useCallback(() => attempt(engine.windows().then(setWindows)), [attempt]);
  useEffect(() => {
    void load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, [load]);

  async function look(id: number) {
    setTaking(true);
    await attempt(engine.lookAt(id).then(onPreview));
    setTaking(false);
  }

  return (
    <section
      aria-label="What Jack sees"
      className="flex w-[42%] min-w-72 max-w-xl flex-col border-r border-line max-[820px]:max-h-[40%] max-[820px]:w-full max-[820px]:max-w-none max-[820px]:border-r-0 max-[820px]:border-b"
    >
      <div className="flex h-12 shrink-0 items-center gap-2 pr-3 pl-4">
        <h2 className="flex-1">{preview ? preview.app : "Show Jack a window"}</h2>
        {preview ? (
          <button
            className="button"
            onClick={() => {
              onPreview(null);
              void attempt(engine.forgetPicture());
            }}
          >
            <X /> Remove picture
          </button>
        ) : (
          <button className="icon" aria-label="Refresh the list" title="Refresh the list" onClick={() => void load()}>
            <RefreshCw />
          </button>
        )}
      </div>

      {preview ? (
        <figure className="flex min-h-0 flex-1 flex-col gap-3 px-4 pb-4">
          <img
            className="min-h-0 rounded-md border border-seeing/40 object-contain object-top"
            src={`data:image/png;base64,${preview.png_base64}`}
            alt={`The picture of ${preview.app} that Jack will see`}
          />
          <figcaption className="text-soft">
            Jack sees this once, with your next message. Then it’s discarded.
          </figcaption>
        </figure>
      ) : (
        <ul aria-busy={!windows || taking} className="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
          {!windows && [70, 50, 60].map((w) => (
            <li key={w} className="px-2 py-3">
              <div className="h-3 rounded bg-raised" style={{ width: `${w}%` }} />
            </li>
          ))}
          {windows?.length === 0 && (
            <li className="p-2 text-soft">
              Open an app you want help with, and it will appear here. Minimised windows can’t be shown.
            </li>
          )}
          {windows?.map((w) => (
            <li key={w.id}>
              <button className="row flex w-full items-center gap-3" disabled={busy || taking} onClick={() => void look(w.id)}>
                <AppWindow className="shrink-0" />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-ink">{w.title}</span>
                  <span className="block truncate text-xs">{w.app}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
