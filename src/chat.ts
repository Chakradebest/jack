// The rules for how a chat changes. Kept apart from the screen so it can be tested.
import type { ChatEvent, Message } from "./engine";

export type Chat = {
  conversation: number | null;
  messages: Message[];
  phase: "idle" | "waking" | "thinking" | "writing";
  note: string | null;
};

export const emptyChat: Chat = { conversation: null, messages: [], phase: "idle", note: null };

export function ask(chat: Chat, content: string, looked_at: string | null = null): Chat {
  return {
    ...chat,
    messages: [...chat.messages, { role: "user", content, looked_at }],
    phase: "thinking",
    note: null,
  };
}

export function receive(chat: Chat, event: ChatEvent): Chat {
  switch (event.kind) {
    case "started":
      return {
        ...chat,
        conversation: event.conversation,
        phase: event.waking ? "waking" : "thinking",
      };
    case "text": {
      const last = chat.messages.at(-1);
      const messages: Message[] =
        chat.phase === "writing" && last?.role === "assistant"
          ? [...chat.messages.slice(0, -1), { ...last, content: last.content + event.text }]
          : [...chat.messages, { role: "assistant", content: event.text, looked_at: null }];
      return { ...chat, messages, phase: "writing" };
    }
    case "finished":
      return { ...chat, phase: "idle" };
    case "stopped":
      return { ...chat, phase: "idle", note: "Stopped." };
    case "failed":
      return { ...chat, phase: "idle", note: event.message };
  }
}
