import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowUp, Check, Mic, MicOff, PanelTop, Pause, Play, RotateCcw, Undo2, Volume2, VolumeX, X } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { engine, on, type Ears, type Lesson, type Settings, type WindowInfo } from "./engine";
import { drawIcon } from "./icon";
import { jackColours, Pointer } from "./Pointer";
import { wearTheme } from "./themes";
import { goesOn, together, understand, withoutName } from "./spoken";

type Mode = "idle" | "ask" | "lesson";

/** Jack's bar: a place to ask, then the answer or the lesson's controls. Gone when idle. */
export default function Bar() {
  const [mode, setMode] = useState<Mode>("idle");
  const [target, setTarget] = useState<WindowInfo | null>(null);
  const [goal, setGoal] = useState("");
  const [lesson, setLesson] = useState<Lesson | null>(null);
  const [step, setStep] = useState(1);
  const [ears, setEars] = useState<Ears>("off");
  const [settings, setSettings] = useState<Settings>();
  const [saying, setSaying] = useState("");
  const [more, setMore] = useState("");
  const level = useRef<HTMLSpanElement>(null);
  const box = useRef<HTMLInputElement>(null);
  const pressed = useRef<{ x: number; y: number } | null>(null);

  const hearing = ears === "listening" || ears === "understanding";
  const planned = mode === "lesson" && lesson?.kind === "plan";
  // As small as what it shows: the words decide the height.
  const words = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (mode === "idle" && !hearing) return void engine.shapeBar(0, 0);
    if (hearing) return void engine.shapeBar(saying ? 450 : 220, 42);
    if (mode === "ask") return void engine.shapeBar(380, 42);
    // A plan is read before anything starts, so it gets the room it needs.
    const most = planned ? 420 : 190;
    const fit = () => void engine.shapeBar(470, Math.min(Math.max(words.current!.offsetHeight + 16, 48), most));
    const changed = new ResizeObserver(fit);
    changed.observe(words.current!);
    return () => changed.disconnect();
  }, [mode, hearing, !!saying, planned]);
  // The icons by the clock and in the taskbar wear the same character and colour.
  const look = settings && [settings.pointer_shape, settings.pointer_colour, settings.icon_style].join();
  useEffect(() => {
    if (!settings) return;
    const icons = (["off", "waiting", "listening"] as const).map((ears) =>
      Array.from(drawIcon(settings, 64, ears).getContext("2d")!.getImageData(0, 0, 64, 64).data));
    void engine.wearIcons(64, icons, drawIcon(settings, 256).toDataURL().split(",")[1]);
  }, [look]);
  useEffect(() => wearTheme(settings?.theme), [settings?.theme]);
  useEffect(() => {
    if (mode === "ask") box.current?.focus();
  }, [mode, target]);

  async function open() {
    setTarget(await engine.currentApp().catch(() => null));
    setMode((m) => (m === "lesson" ? m : "ask"));
  }

  function begin(window: WindowInfo | null, wanted: string) {
    setGoal(wanted);
    setMore("");
    setTarget(window);
    setLesson({ kind: "thinking", searching: false });
    setStep(1);
    setMode("lesson");
    engine
      .ask(window?.id ?? null, wanted)
      .catch((e) => setLesson({ kind: "problem", message: String(e) }));
  }

  /** Before the first step, everything they say still belongs to the plan. */
  function add(words: string) {
    setGoal(together(now.current.goal, words));
    setMore("");
    void engine.tellLesson({ add: words });
  }

  function dismiss(how: string) {
    const running = now.current.mode === "lesson" && !["done", "problem", "answer"].includes(now.current.lesson?.kind ?? "");
    if (running) void engine.stop(how);
    else setMode("idle");
  }

  async function onHeard(words: string) {
    const live = now.current.mode === "lesson" && ["thinking", "plan", "looking", "step", "paused", "check"].includes(now.current.lesson?.kind ?? "");
    const meant = understand(words, live);
    if ("nudge" in meant) return void engine.tellLesson(meant.nudge);
    // Said before Jack has begun, so it belongs to what they already asked for.
    if (meant.goal && live && now.current.lesson?.kind === "plan") return add(meant.goal);
    if (meant.goal && live && now.current.lesson?.kind === "thinking") return begin(now.current.target, together(now.current.goal, meant.goal));
    // In the middle of a step it may be a question, a problem or a change. Jack works that out.
    if (meant.goal && live) return void engine.tellLesson({ add: meant.goal });
    const answered = now.current.mode === "lesson" && now.current.lesson?.kind === "answer";
    const wish = answered && goesOn(words) ? together(now.current.goal, meant.goal) : meant.goal;
    if (wish) begin(await engine.currentApp().catch(() => null), wish);
  }
  // The listeners below are set up once, so they read the latest values from here.
  const now = useRef({ mode, lesson, goal, target, onHeard });
  now.current = { mode, lesson, goal, target, onHeard };

  useEffect(() => {
    const listening = [
      listen("summon", open),
      listen("dismiss", () => dismiss("Jack’s icon")),
      listen("settings", () => void engine.settings().then(setSettings)),
      listen<Ears>("ears", (e) => {
        if (e.payload !== "understanding") setSaying("");
        setEars(e.payload);
      }),
      listen<string>("hearing", (e) => setSaying(withoutName(e.payload))),
      listen<string>("heard", (e) => void now.current.onHeard(e.payload)),
      listen<string>("new-wish", async (e) => begin(await engine.currentApp().catch(() => now.current.target), e.payload)),
      listen<number>("ear-level", (e) => level.current?.style.setProperty("scale", String(1 + e.payload * 0.9))),
      listen<Lesson>("lesson", ({ payload }) => {
        if (payload.kind === "ended") return setMode("idle");
        if (payload.kind === "hidden" || payload.kind === "moved" || payload.kind === "hit") return;
        setMode("lesson");
        // The plan stays readable until the first step is there.
        if (payload.kind === "looking" && now.current.lesson?.kind === "plan") return;
        if ("step" in payload) setStep(payload.step);
        setLesson(payload);
      }),
    ];
    // Clicking anywhere else closes it, unless something is already typed.
    const away = () => now.current.mode === "ask" && !now.current.goal.trim() && setMode("idle");
    const escape = (e: KeyboardEvent) => e.key === "Escape" && dismiss("Esc");
    window.addEventListener("blur", away);
    window.addEventListener("keydown", escape);
    void engine.ears().then(setEars);
    void engine.settings().then(setSettings);
    return () => {
      window.removeEventListener("blur", away);
      window.removeEventListener("keydown", escape);
      listening.forEach((l) => void l.then((stop) => stop()));
    };
  }, []);

  // Always visible, and always one click to close the microphone.
  const canHear = ears !== "off" && ears !== "unavailable";
  const mic = (
    <button
      type="button"
      className="icon mic"
      data-ears={ears}
      aria-pressed={canHear}
      aria-label={canHear ? "Turn the microphone off" : "Turn the microphone on"}
      title={
        ears === "unavailable" ? "No microphone found, or the voice files are missing"
        : ears === "waiting" && mode === "lesson" && lesson?.kind !== "paused" ? "Just talk, Jack is listening. Click to turn the microphone off"
        : ears === "waiting" ? "Waiting for “Hey Jack”. Click to turn the microphone off"
        : ears === "off" ? "The microphone is closed. Hold Ctrl+Alt+J to talk, or click to change it"
        : "Listening. Click to turn the microphone off"
      }
      onClick={() => void engine.changeSetting("microphone", !on(settings, "microphone"))}
    >
      <span ref={level} />
      {canHear ? <Mic /> : <MicOff />}
    </button>
  );

  // Click it to open or close. While open, it is also the handle to move the bar.
  const grip = (
    <button
      className="grip"
      data-busy={mode === "lesson" && (lesson?.kind === "looking" || lesson?.kind === "thinking")}
      aria-label="Move or close Jack"
      title="Drag to move, click to close"
      onPointerDown={(e) => {
        if (e.button === 0) pressed.current = { x: e.clientX, y: e.clientY };
      }}
      onPointerMove={(e) => {
        const from = pressed.current;
        if (from && Math.hypot(e.clientX - from.x, e.clientY - from.y) > 4) {
          pressed.current = null;
          void getCurrentWindow().startDragging();
        }
      }}
      onPointerUp={() => {
        if (pressed.current && mode === "ask") setMode("idle");
        pressed.current = null;
      }}
    >
      <Pointer shape={settings?.pointer_shape} />
    </button>
  );

  const speaks = on(settings, "speak");
  const speaker = (
    <button
      type="button"
      className="icon"
      aria-pressed={!speaks}
      aria-label={speaks ? "Mute Jack" : "Unmute Jack"}
      title={speaks ? "Mute Jack’s voice" : "Jack’s voice is muted"}
      onClick={() => void engine.changeSetting("speak", !speaks)}
    >
      {speaks ? <Volume2 /> : <VolumeX />}
    </button>
  );
  const colour = jackColours(settings);

  if (hearing) {
    return (
      <div className="bar" data-mode={mode} style={colour}>
        {grip}
        <p className="bar-text min-w-0 flex-1" data-saying={!!saying}>{saying ? <bdi>{saying}</bdi> : ears === "listening" ? "I’m listening" : "One moment"}</p>
        {ears === "listening" && (
          <button className="icon" aria-label="That’s everything" title="That’s everything, go ahead" onClick={() => void engine.finishTalking()}>
            <Check />
          </button>
        )}
        {mic}
      </div>
    );
  }

  if (mode === "idle") return null;

  if (mode === "ask") {
    return (
      <form
        className="bar" data-mode={mode}
        style={colour}
        onSubmit={(e) => {
          e.preventDefault();
          if (goal.trim()) begin(target, goal.trim());
        }}
      >
        {grip}
        <input
          ref={box}
          className="bar-input"
          aria-label="Ask Jack"
          placeholder="Ask Jack anything"
          title={target ? `Jack can look at ${target.app} to help` : undefined}
          maxLength={24000}
          value={goal}
          onChange={(e) => setGoal(e.target.value)}
        />
        {mic}
        <button type="button" className="icon" aria-label="Conversations and settings" title="Conversations and settings" onClick={() => void engine.openMain()}>
          <PanelTop />
        </button>
        <button className="icon send" aria-label="Ask" title="Ask (Enter)" disabled={!goal.trim()}>
          <ArrowUp />
        </button>
        <button type="button" className="icon" aria-label="Close Jack" title="Close (Esc)" onClick={() => setMode("idle")}>
          <X />
        </button>
      </form>
    );
  }

  const over = lesson?.kind === "done" || lesson?.kind === "problem" || lesson?.kind === "answer";
  return (
    <div className="bar" data-mode={mode} style={colour}>
      {grip}
      <div ref={words} className="min-w-0 flex-1" role="status">
        <p className="bar-text" data-long={lesson?.kind === "answer" || lesson?.kind === "plan"}>
          {lesson?.kind === "thinking" && (lesson.searching ? "Looking it up" : "Thinking")}
          {lesson?.kind === "answer" && lesson.say}
          {lesson?.kind === "plan" && (lesson.heard.length ? `I heard: ${lesson.heard.join(" · ")}` : `${lesson.parts.length} parts. ${lesson.facts}`)}
          {lesson?.kind === "looking" && (lesson.again ? "Finding another way" : `Looking at ${target?.app ?? "your app"}`)}
          {lesson?.kind === "step" && lesson.say}
          {lesson?.kind === "paused" && "Paused. Nothing is being looked at."}
          {lesson?.kind === "check" && "Is that what you wanted?"}
          {lesson?.kind === "done" && lesson.say}
          {lesson?.kind === "problem" && lesson.message}
        </p>
        <p className={planned ? "text-xs text-soft" : "truncate text-xs text-soft"}>
          {lesson?.kind === "plan" ? lesson.heard.length > 0 && lesson.facts
            : lesson?.kind === "step"
            ? lesson.part
              ? `Part ${lesson.part.number} of ${lesson.part.total}: ${lesson.part.title}`
              : lesson.mark && (lesson.action === "click" || lesson.action === "double-click") ? `Step ${step}: ${goal}`
              : "Take your time. I’m watching, and go on when it’s done."
            : lesson?.kind === "answer" && lesson.sources.length ? `From ${lesson.sources.join(", ")}`
            : over || lesson?.kind === "thinking" ? goal
            : `Step ${step}: ${goal}`}
        </p>
        {lesson?.kind === "plan" && (
          <ol className="plan">
            {lesson.parts.map((p) => <li key={p}>{p}</li>)}
          </ol>
        )}
        {lesson?.kind === "plan" && lesson.waiting && (
          <form
            className="mt-1.5 flex items-center gap-1.5"
            onSubmit={(e) => {
              e.preventDefault();
              if (more.trim()) add(more.trim());
              else void engine.tellLesson("next");
            }}
          >
            <input
              className="more"
              aria-label="Add or change something"
              placeholder={ears === "waiting" ? "Keep talking, or type a change" : "Add or change something"}
              maxLength={4000}
              value={more}
              onChange={(e) => setMore(e.target.value)}
            />
            <button className="button send">{more.trim() ? "Add" : "Start"}</button>
          </form>
        )}
        {lesson?.kind === "answer" && lesson.next.length > 0 && (
          <p className="mt-2 flex gap-1.5">
            {lesson.next.map((n) => (
              <button key={n} className="suggestion" title={n} onClick={() => begin(target, n)}>{n}</button>
            ))}
          </p>
        )}
      </div>
      {lesson?.kind === "step" && (
        <>
          <button className="icon" aria-label="I’ve done it" title="I’ve done it, go on" onClick={() => void engine.tellLesson("next")}>
            <Check />
          </button>
          <button className="icon" aria-label="That’s not right" title="That’s not right. Look again" onClick={() => void engine.tellLesson("wrong")}>
            <RotateCcw />
          </button>
          <button className="icon" aria-label="The step before" title="Too fast? Show the step before again" onClick={() => void engine.tellLesson("back")}>
            <Undo2 />
          </button>
          <button className="icon" aria-label="Pause" title="Pause" onClick={() => void engine.tellLesson("pause")}>
            <Pause />
          </button>
        </>
      )}
      {lesson?.kind === "check" && (
        <>
          <button className="button send" onClick={() => void engine.tellLesson("next")}>
            <Check /> Yes
          </button>
          <button className="button" onClick={() => void engine.tellLesson("wrong")}>
            Not yet
          </button>
        </>
      )}
      {lesson?.kind === "paused" && (
        <button className="button send" onClick={() => void engine.tellLesson("next")}>
          <Play /> Continue
        </button>
      )}
      {over && (
        <button
          className="button send"
          onClick={() => {
            if (lesson?.kind !== "problem") setGoal("");
            setMode("ask");
            void open();
          }}
        >
          {lesson?.kind === "problem" ? "Try again" : lesson?.kind === "answer" ? "Ask more" : "What’s next?"}
        </button>
      )}
      {speaker}
      {mic}
      <button
        className="icon"
        aria-label="End lesson"
        title="End lesson"
        // While it is still looking, only the stop signal can interrupt the model.
        onClick={() => (over ? setMode("idle") : void engine.stop("the X"))}
      >
        <X />
      </button>
    </div>
  );
}
