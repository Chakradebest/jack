import { ArrowUp, Eye } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Chat } from "./chat";
import type { Status } from "./engine";

/** The right side: messages, and the box to write in. */
export function Conversation(props: {
  chat: Chat;
  status?: Status;
  seeing?: string;
  onSend: (text: string) => Promise<void>;
}) {
  const { chat, status, seeing } = props;
  const [draft, setDraft] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLTextAreaElement>(null);
  const text = draft.trim();
  const canSend = !!text && chat.phase === "idle";

  // Follow new text, unless you scrolled up to read something.
  const following = useRef(true);
  useEffect(() => {
    if (following.current && list.current) list.current.scrollTop = list.current.scrollHeight;
  }, [chat]);
  useEffect(() => {
    if (seeing) box.current?.focus();
  }, [seeing]);

  function submit() {
    if (!canSend) return;
    setDraft("");
    following.current = true;
    void props.onSend(text);
  }

  const waiting =
    chat.phase === "waking" ? "Waking the model. The first answer can take a minute."
    : chat.phase === "thinking" ? "Thinking"
    : null;

  return (
    <section aria-label="Conversation" className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div
        ref={list}
        className="min-h-0 flex-1 space-y-5 overflow-y-auto px-6 py-5 select-text"
        onScroll={(e) => {
          const { scrollHeight, scrollTop, clientHeight } = e.currentTarget;
          following.current = scrollHeight - scrollTop - clientHeight < 40;
        }}
      >
        {!chat.messages.length && (
          <p className="max-w-[44ch] text-soft">
            {status?.problem
              ? status.problem
              : "Ask a question, or show Jack a window and ask about what’s on it."}
          </p>
        )}
        {chat.messages.map((m, i) => (
          <article key={i} data-from={m.role} className={m.role === "user" ? "mine" : "max-w-[68ch]"}>
            <h3 className="sr-only">{m.role === "user" ? "You" : "Jack"}</h3>
            {m.looked_at && (
              <p className="sense mb-1 text-xs text-seeing">
                <Eye /> Showed {m.looked_at}
              </p>
            )}
            <p className="text-base leading-relaxed break-words whitespace-pre-wrap">{m.content}</p>
          </article>
        ))}
        {(waiting ?? chat.note) && <p className="text-soft">{waiting ?? chat.note}</p>}
      </div>

      <form
        className="composer mx-4 mb-4 flex items-end gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <textarea
          ref={box}
          aria-label="Message Jack"
          placeholder={seeing ? `Ask about ${seeing}` : "Ask Jack"}
          autoFocus
          rows={1}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            // Enter sends, Shift+Enter adds a line. Ignore Enter used to pick a character.
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              submit();
            }
          }}
        />
        <button className="icon send" aria-label="Send" title="Send (Enter)" disabled={!canSend}>
          <ArrowUp />
        </button>
      </form>
    </section>
  );
}
