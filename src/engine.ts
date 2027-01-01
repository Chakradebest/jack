// The only file that talks to the Rust engine. Everything else uses these functions.
import { Channel, invoke } from "@tauri-apps/api/core";

export type Conversation = { id: number; title: string };
export type Message = { role: "user" | "assistant"; content: string; looked_at: string | null };
export type WindowInfo = { id: number; title: string; app: string };
export type Preview = { app: string; png_base64: string };
export type Activity = { id: number; at: string; what: string; approved_by: string };
export type KeyName = "ai" | "voice" | "google";
/** Every choice, by name. Yes and no are the words "true" and "false". */
export type Settings = Record<string, string>;
export const on = (settings: Settings | undefined, name: string) => settings?.[name] === "true";
export type Memory = { id: number; what: string };
/** `parts` are named groups of lessons. Without an `app`, it is taught in a chat. */
export type Course = { id: string; name: string; app: string | null; parts: [string, string[]][]; done: string[] };
export type ApprovalRequest = { id: number; description: string };
export type Status = {
  problem: string | null;
  installed: { name: string; size: number }[];
  ready: boolean;
  installing: boolean;
  stop_key_ready: boolean;
  hears: Ears;
};
export type Snapshot = {
  saved: Conversation[];
  status: Status;
  settings: Settings;
  activity: Activity[];
};
/** Real pixels, measured from the main screen's top left corner. */
export type Rect = { x: number; y: number; w: number; h: number };
export type Mark = { rect: Rect; level: "confirmed" | "likely" | "area" };
export type Lesson =
  | { kind: "thinking"; searching: boolean }
  | { kind: "answer"; say: string; sources: string[]; next: string[] }
  | { kind: "plan"; heard: string[]; facts: string; parts: string[]; waiting: boolean }
  | { kind: "looking"; step: number; again: boolean }
  | { kind: "step"; step: number; say: string; why: string; mark: Mark | null; from: [number, number]; action?: "click" | "double-click" | "drag" | "type" | "do"; to?: Rect | null; part?: { number: number; total: number; title: string } | null; window?: Rect }
  | { kind: "hit" }
  | { kind: "hidden"; hidden: boolean }
  | { kind: "moved"; mark: Mark }
  | { kind: "paused" }
  | { kind: "check" }
  | { kind: "done"; say: string }
  | { kind: "ended" }
  | { kind: "problem"; message: string };
export type Ears = "off" | "waiting" | "listening" | "understanding" | "unavailable";
export type ChatEvent =
  | { kind: "started"; conversation: number; waking: boolean }
  | { kind: "text"; text: string }
  | { kind: "finished" }
  | { kind: "stopped" }
  | { kind: "failed"; message: string };

export const gigabytes = (bytes: number) => `${(bytes / 1e9).toFixed(1)} GB`;

export const engine = {
  status: () => invoke<Status>("status"),
  settings: () => invoke<Settings>("settings"),
  changeSetting: (key: string, value: string | boolean) =>
    invoke<Settings>("change_setting", { key, value: String(value) }),
  conversations: () => invoke<Conversation[]>("conversations"),
  messages: (conversation: number) => invoke<Message[]>("messages", { conversation }),
  activity: () => invoke<Activity[]>("activity"),
  stop: (how: string) => invoke<void>("stop_everything", { how }),
  requestDelete: (conversation: number) =>
    invoke<ApprovalRequest>("request_delete", { conversation }),
  requestClearActivity: () => invoke<ApprovalRequest>("request_clear_activity"),
  answerRequest: (id: number, allow: boolean) => invoke<void>("answer_request", { id, allow }),
  openGuides: () => invoke<void>("open_guides"),
  memories: () => invoke<Memory[]>("memories"),
  addMemory: (what: string) => invoke<void>("add_memory", { what }),
  changeMemory: (id: number, what: string) => invoke<void>("change_memory", { id, what }),
  requestForget: (id: number | null) => invoke<ApprovalRequest>("request_forget", { id }),
  courses: () => invoke<Course[]>("courses"),
  makeCourse: (subject: string) => invoke<string>("make_course", { subject }),
  startLesson: (course: string, lesson: string) => invoke<void>("start_lesson", { course, lesson }),
  setLearned: (course: string, lesson: string, done: boolean) => invoke<void>("set_learned", { course, lesson, done }),
  requestDeleteCourse: (course: string) => invoke<ApprovalRequest>("request_delete_course", { course }),
  windows: () => invoke<WindowInfo[]>("windows_to_look_at"),
  lookAt: (window: number) => invoke<Preview>("look_at", { window }),
  forgetPicture: () => invoke<void>("forget_picture"),
  openMain: () => invoke<void>("open_main"),
  ears: () => invoke<Ears>("ear_state"),
  saveKey: (name: KeyName, key: string) => invoke<void>("save_key", { name, key }),
  hasKey: (name: KeyName) => invoke<boolean>("has_key", { name }),
  tryVoice: () => invoke<void>("try_voice"),
  /** Has the person added a recording for Jack to speak like? */
  ownVoice: () => invoke<boolean>("own_voice"),
  currentApp: () => invoke<WindowInfo | null>("current_app"),
  ask: (window: number | null, goal: string) => invoke<void>("ask_jack", { window, goal }),
  tellLesson: (nudge: "next" | "wrong" | "pause" | "end" | "back" | { add: string }) => invoke<void>("tell_lesson", { nudge }),
  finishTalking: () => invoke<void>("finish_talking"),
  setUp: (edition: string) => invoke<void>("set_up", { edition }),
  stopSetUp: () => invoke<void>("stop_set_up"),
  wearIcons: (size: number, icons: number[][], png: string) => invoke<void>("wear_icons", { size, icons, png }),
  shapeBar: (width: number, height: number) => invoke<void>("shape_bar", { width, height }),
  send(conversation: number | null, message: string, onEvent: (e: ChatEvent) => void) {
    const events = new Channel<ChatEvent>();
    events.onmessage = onEvent;
    return invoke<void>("send_message", { conversation, message, events });
  },
};
