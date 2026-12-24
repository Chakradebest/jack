import { listen } from "@tauri-apps/api/event";
import { Bookmark, CircleHelp, Cpu, Eye, EyeOff, GraduationCap, History, Mic, MicOff, Plus, Settings2, Square, Trash2 } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { ask, emptyChat, receive, type Chat } from "./chat";
import { Conversation } from "./Conversation";
import {
  engine,
  type ApprovalRequest,
  type Preview,
  type Snapshot,
  type Status,
} from "./engine";
import { HelpPage } from "./HelpPage";
import { LearnPage } from "./LearnPage";
import { LookPane } from "./LookPane";
import { MemoryPage } from "./MemoryPage";
import { SettingsPage } from "./SettingsPage";
import { SetupPage } from "./SetupPage";
import { wearTheme } from "./themes";

type Page = "chat" | "learn" | "memory" | "settings" | "help";
const PAGES = [["learn", "Learn", GraduationCap], ["memory", "Memory", Bookmark], ["settings", "Settings", Settings2], ["help", "Help", CircleHelp]] as const;

export default function App() {
  const [data, setData] = useState<Snapshot | null>(null);
  const [chat, setChat] = useState<Chat>(emptyChat);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [page, setPage] = useState<Page>("chat");
  const [request, setRequest] = useState<ApprovalRequest | null>(null);
  const [changed, setChanged] = useState(0);
  const [problem, setProblem] = useState<string | null>(null);
  const history = useRef<HTMLDivElement>(null);
  const busy = chat.phase !== "idle";

  const attempt = useCallback(
    (work: Promise<unknown>) => work.catch((e) => setProblem(String(e))),
    [],
  );
  const refresh = useCallback(
    () =>
      attempt(
        Promise.all([
          engine.conversations(),
          engine.status(),
          engine.settings(),
          engine.activity(),
        ]).then(([saved, status, settings, activity]) =>
          setData({ saved, status, settings, activity }),
        ),
      ),
    [attempt],
  );

  useEffect(() => wearTheme(data?.settings.theme), [data?.settings.theme]);
  useEffect(() => {
    void refresh();
    window.addEventListener("focus", refresh);
    const changed = listen("settings", refresh);
    // An emergency stop also cancels waiting requests and discards the picture.
    const listening = listen("stopped", () => {
      setRequest(null);
      setPreview(null);
      void refresh();
    });
    return () => {
      window.removeEventListener("focus", refresh);
      void changed.then((stop) => stop());
      void listening.then((stop) => stop());
    };
  }, [refresh]);

  async function send(text: string, from = chat) {
    setChat(ask(from, text, preview?.app ?? null));
    setPreview(null);
    try {
      await engine.send(from.conversation, text, (e) => setChat((c) => receive(c, e)));
    } catch (e) {
      setChat((c) => receive(c, { kind: "failed", message: String(e) }));
    }
    void refresh();
  }

  function show(next: Chat) {
    history.current?.hidePopover();
    setPage("chat");
    setChat(next);
  }

  async function answer(allow: boolean) {
    if (!request) return;
    setRequest(null);
    await attempt(engine.answerRequest(request.id, allow));
    setChanged((n) => n + 1);
    const saved = await engine.conversations();
    if (chat.conversation && !saved.some((c) => c.id === chat.conversation)) setChat(emptyChat);
    void refresh();
  }

  const title = data?.saved.find((c) => c.id === chat.conversation)?.title;

  return (
    <div className="flex h-screen flex-col">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b border-line px-3">
        <button className="icon" popoverTarget="history" aria-label="Conversations" title="Conversations">
          <History />
        </button>
        <button className="icon" aria-label="New conversation" title="New conversation" disabled={busy} onClick={() => show(emptyChat)}>
          <Plus />
        </button>
        <h1 className="min-w-0 flex-1 truncate pl-1">
          {page !== "chat" ? PAGES.find(([id]) => id === page)![1] : data?.status.problem ? "Welcome" : (title ?? "New conversation")}
        </h1>
        <Senses chat={chat} status={data?.status} online={data?.settings.ai === "online"} seeing={preview?.app} />
        <button
          className={`button ml-2 ${busy ? "text-stop" : ""}`}
          title={data?.status.stop_key_ready === false ? "Stop everything (the shortcut is used by another app)" : "Stop everything (Ctrl+Alt+Backspace)"}
          onClick={() => void attempt(engine.stop("the Stop button"))}
        >
          <Square /> Stop
        </button>
        {PAGES.map(([id, name, Icon]) => (
          <button key={id} className="icon" aria-label={name} title={name} aria-pressed={page === id}
            onClick={() => {
              setPage(page === id ? "chat" : id);
              void refresh();
            }}
          >
            <Icon />
          </button>
        ))}
      </header>

      <div id="history" popover="auto" ref={history} className="floating w-80">
        {data?.saved.length === 0 && (
          <p className="p-3 text-soft">Your conversations are kept here, on this PC.</p>
        )}
        <ul className="max-h-96 overflow-y-auto">
          {data?.saved.map((c) => (
            <li key={c.id} className="flex items-center">
              <button
                className="row min-w-0 flex-1 truncate"
                aria-current={chat.conversation === c.id}
                disabled={busy}
                onClick={() =>
                  void attempt(
                    engine.messages(c.id).then((messages) => show({ ...emptyChat, conversation: c.id, messages })),
                  )
                }
              >
                {c.title}
              </button>
              <button
                className="icon"
                aria-label={`Delete ${c.title}`}
                title="Delete conversation"
                disabled={busy}
                onClick={() => {
                  history.current?.hidePopover();
                  void attempt(engine.requestDelete(c.id).then(setRequest));
                }}
              >
                <Trash2 />
              </button>
            </li>
          ))}
        </ul>
      </div>

      {problem && (
        <div role="alert" className="flex items-center gap-3 border-b border-line bg-raised px-4 py-2">
          <p className="flex-1">{problem}</p>
          <button className="button" onClick={() => setProblem(null)}>
            Dismiss
          </button>
        </div>
      )}

      {page === "chat" && data && data.settings.ai === "local" && (data.status.installing || data.status.problem) ? (
        <SetupPage installing={data.status.installing} onDone={() => void refresh()} />
      ) : page === "learn" ? (
        <LearnPage busy={busy} attempt={attempt} onAsk={setRequest} changed={changed}
          onTeach={(text) => {
            setPage("chat");
            void send(text, emptyChat);
          }} />
      ) : page === "memory" ? (
        <MemoryPage online={data?.settings.ai === "online"} attempt={attempt} onAsk={setRequest} changed={changed} />
      ) : page === "help" ? (
        <HelpPage />
      ) : page === "settings" && data ? (
        <SettingsPage
          data={data}
          busy={busy}
          onChange={(key, value) => void attempt(engine.changeSetting(key, value).then(refresh))}
          onClearActivity={() => void attempt(engine.requestClearActivity().then(setRequest))}
        />
      ) : (
        <main className="flex min-h-0 flex-1 max-[820px]:flex-col">
          <LookPane preview={preview} busy={busy} onPreview={setPreview} attempt={attempt} />
          <Conversation chat={chat} status={data?.status} seeing={preview?.app} onSend={send} />
        </main>
      )}

      {request && <Approval request={request} onAnswer={answer} />}
    </div>
  );
}

/** What Jack can perceive right now. Every word here must be true. */
function Senses(props: { chat: Chat; status?: Status; online?: boolean; seeing?: string }) {
  const { chat, status, online, seeing } = props;
  const model =
    chat.phase === "waking" ? "Waking up"
    : chat.phase === "thinking" ? "Thinking"
    : chat.phase === "writing" ? "Answering"
    : online ? "Online"
    : status?.problem ? "AI files missing"
    : status?.ready ? "Ready"
    : "Asleep";
  return (
    <ul aria-label="What Jack can sense" className="flex shrink-0 gap-4 text-xs text-soft">
      <li className="sense max-[700px]:hidden">
        {status?.hears === "off" || status?.hears === "unavailable" ? <><MicOff /> Can’t hear</> : <><Mic /> Hears “Hey Jack”</>}
      </li>
      <li className={`sense ${seeing ? "text-seeing" : ""}`}>
        {seeing ? <Eye /> : <EyeOff />} {seeing ? `Seeing ${seeing}` : "Sees nothing"}
      </li>
      <li role="status" className={`sense ${chat.phase !== "idle" ? "text-thinking" : ""}`} title="Asleep means Jack is using no graphics memory">
        <Cpu /> {model}
      </li>
    </ul>
  );
}

function Approval(props: { request: ApprovalRequest; onAnswer: (allow: boolean) => void }) {
  const box = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    box.current?.showModal();
  }, []);
  return (
    <dialog
      ref={box}
      aria-labelledby="approval"
      onCancel={(e) => {
        e.preventDefault();
        props.onAnswer(false);
      }}
    >
      <h2 id="approval">{props.request.description}?</h2>
      <p className="mt-1 text-soft">This can’t be undone.</p>
      <div className="mt-5 flex justify-end gap-2">
        <button className="button" autoFocus onClick={() => props.onAnswer(false)}>
          Cancel
        </button>
        <button className="button text-stop" onClick={() => props.onAnswer(true)}>
          Delete
        </button>
      </div>
    </dialog>
  );
}
