import { expect, test } from "vitest";
import { ask, emptyChat, receive } from "./chat";

const started = { kind: "started", conversation: 4, waking: true } as const;

test("pieces of text join into one answer", () => {
  let chat = receive(ask(emptyChat, "Hi"), started);
  expect(chat.phase).toBe("waking");
  chat = receive(chat, { kind: "text", text: "Hel" });
  chat = receive(chat, { kind: "text", text: "lo" });
  chat = receive(chat, { kind: "finished" });
  expect(chat.messages).toEqual([
    { role: "user", content: "Hi", looked_at: null },
    { role: "assistant", content: "Hello", looked_at: null },
  ]);
  expect(chat).toMatchObject({ conversation: 4, phase: "idle", note: null });
});

test("a second answer doesn't join onto the first", () => {
  let chat = emptyChat;
  for (const word of ["one", "two"]) {
    chat = receive(ask(chat, "?"), started);
    chat = receive(receive(chat, { kind: "text", text: word }), { kind: "finished" });
  }
  expect(chat.messages.map((m) => m.content)).toEqual(["?", "one", "?", "two"]);
});

test("stopping keeps what was written and says so", () => {
  let chat = receive(ask(emptyChat, "Hi"), started);
  chat = receive(receive(chat, { kind: "text", text: "Par" }), { kind: "stopped" });
  expect(chat.messages.at(-1)?.content).toBe("Par");
  expect(chat).toMatchObject({ phase: "idle", note: "Stopped." });
});
