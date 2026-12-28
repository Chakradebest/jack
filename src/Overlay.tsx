import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { engine, type Lesson, type Mark, type Rect, type Settings } from "./engine";
import { jackColours, Pointer } from "./Pointer";
import { advance, settled, spring } from "./spring";

type State = "gone" | "looking" | "travelling" | "there" | "hit" | "note";
const still = matchMedia("(prefers-reduced-motion: reduce)");
const between = (low: number, v: number, high: number) => Math.max(low, Math.min(v, high));

/** The see-through layer over the screen, where Jack's pointer shows what to click. */
export default function Overlay() {
  const pointer = useRef<SVGSVGElement>(null);
  const outline = useRef<HTMLDivElement>(null);
  const bubble = useRef<HTMLDivElement>(null);
  const drop = useRef<HTMLDivElement>(null);
  const [step, setStep] = useState<Extract<Lesson, { kind: "step" }> | null>(null);
  const [state, setState] = useState<State>("gone");
  const [hidden, setHidden] = useState(false);
  const [settings, setSettings] = useState<Settings>();

  useEffect(() => {
    // x is a little slower than y, which bends the path like a hand movement.
    const x = spring(0, 0.72);
    const y = spring(0, 0.56);
    const tilt = spring(0, 0.35);
    let size = 1;
    let origin = [0, 0];
    let goal: Mark | null = null;
    let visible = false;
    let last = 0;
    let frame = 0;
    let to: Rect | null = null;
    let demo = 0;
    let note: Rect | null = null;

    const local = (r: Rect) => {
      const scale = devicePixelRatio;
      return { x: (r.x - origin[0]) / scale, y: (r.y - origin[1]) / scale, w: r.w / scale, h: r.h / scale };
    };

    function draw() {
      pointer.current!.style.transform = `translate(${x.at}px, ${y.at}px) rotate(${tilt.at}deg) scale(${size * (1 + between(0, Math.hypot(x.speed, y.speed) / 9000, 0.22))})`;
    }

    /** Puts the outline on the target and the bubble next to it, never on top of it. */
    function place() {
      if (note) {
        const app = local(note);
        const { offsetWidth: w } = bubble.current!;
        bubble.current!.style.translate = `${between(12, app.x + (app.w - w) / 2, innerWidth - w - 12)}px ${Math.max(12, app.y + app.h * 0.14)}px`;
        return;
      }
      if (!goal) return;
      const box = local(goal.rect);
      Object.assign(outline.current!.style, {
        translate: `${box.x - 5}px ${box.y - 5}px`,
        width: `${box.w + 10}px`,
        height: `${box.h + 10}px`,
      });
      const { offsetWidth: w, offsetHeight: h } = bubble.current!;
      const under = Math.max(y.to + 26 * size, box.y + box.h + 14);
      const fits = under + h < innerHeight - 100;
      const top = fits ? under : box.y - h - 14;
      const left = top < 12 ? (box.x + box.w + 34 + w < innerWidth ? box.x + box.w + 34 : box.x - w - 14) : x.to + 14 * size;
      bubble.current!.style.translate = `${between(12, left, innerWidth - w - 12)}px ${between(12, top, innerHeight - h - 12)}px`;
    }

    function tick(now: number) {
      const seconds = Math.min((now - last) / 1000, 0.1);
      last = now;
      // Lean into the movement, then straighten up on arrival.
      tilt.to = between(-16, x.speed / 90, 16);
      for (const s of [x, y, tilt]) still.matches ? ((s.at = s.to), (s.speed = 0)) : advance(s, seconds);
      if (goal && Math.hypot(x.at - x.to, y.at - y.to) < 5) setState((s) => (s === "travelling" ? "there" : s));
      draw();
      frame = [x, y, tilt].every(settled) ? 0 : requestAnimationFrame(tick);
    }

    function aim(mark: Mark) {
      goal = mark;
      const box = local(mark.rect);
      // The tip rests low on the target, so its label stays readable.
      x.to = box.x + box.w * (mark.level === "area" ? 0.5 : 0.72);
      y.to = box.y + box.h * (mark.level === "area" ? 0.5 : 0.68);
      place();
    }

    /** For a drag: shows the whole movement again and again, from the thing to where it goes. */
    function showDrag() {
      if (!goal || !to) return;
      const [start, end] = [local(goal.rect), local(to)];
      const middle = (b: Rect) => [b.x + b.w * 0.6, b.y + b.h * 0.6];
      const there = x.to === middle(end)[0];
      [x.to, y.to] = middle(there ? start : end);
      // Going back is not part of the lesson, so it happens unseen.
      pointer.current!.style.opacity = there ? "0" : "1";
      if (there) [x.at, y.at, x.speed, y.speed] = [x.to, y.to, 0, 0];
      last = performance.now();
      frame ||= requestAnimationFrame(tick);
      demo = window.setTimeout(showDrag, there ? 350 : 1900);
    }

    function on(news: Lesson) {
      if (news.kind !== "hidden" && news.kind !== "moved") {
        clearTimeout(demo);
        pointer.current!.style.opacity = "";
        if (news.kind !== "step") to = null;
      }
      switch (news.kind) {
        case "looking":
          goal = null;
          note = null;
          setHidden(false);
          return setState(visible ? "looking" : "gone");
        case "step":
          setStep(news);
          if (!news.mark) {
            // Nothing to point at: the words wait at the top of the app itself.
            visible = false;
            goal = null;
            note = news.window ?? null;
            setState(note ? "note" : "gone");
            return void requestAnimationFrame(place);
          }
          note = null;
          // The first time, it comes out of the person's own pointer.
          if (!visible) {
            const at = local({ x: news.from[0], y: news.from[1], w: 0, h: 0 });
            [x.at, y.at] = [at.x, at.y];
          }
          visible = true;
          setState("travelling");
          aim(news.mark);
          to = news.to ?? null;
          if (to) {
            const box = local(to);
            Object.assign(drop.current!.style, { translate: `${box.x}px ${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
            demo = window.setTimeout(showDrag, 1700);
          }
          last = performance.now();
          return void (frame ||= requestAnimationFrame(tick));
        case "moved":
          // Stay glued to the app while its window is dragged.
          aim(news.mark);
          [x.at, y.at] = [x.to, y.to];
          // The drop place moved too; words still say where it is.
          to = null;
          clearTimeout(demo);
          pointer.current!.style.opacity = "";
          return draw();
        case "hit":
          return setState("hit");
        case "hidden":
          return setHidden(news.hidden);
        default:
          visible = false;
          goal = null;
          note = null;
          setState("gone");
      }
    }

    async function adjust() {
      const s = await engine.settings();
      size = Number(s.pointer_size);
      x.response = 0.72 / Number(s.pointer_speed);
      y.response = 0.56 / Number(s.pointer_speed);
      setSettings(s);
      draw();
    }
    void adjust();
    const listening = [
      listen("settings", adjust),
      listen<number[]>("overlay-origin", (e) => void (origin = e.payload)),
      listen<Lesson>("lesson", (e) => on(e.payload)),
    ];
    const resized = new ResizeObserver(place); // the bubble's size changes with its words
    resized.observe(bubble.current!);
    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(demo);
      resized.disconnect();
      listening.forEach((l) => void l.then((stop) => stop()));
    };
  }, []);

  const level = step?.mark?.level;
  return (
    <div className="overlay" data-state={state} data-hidden={hidden} data-level={level} data-step={step?.step}
      style={{ ...jackColours(settings), "--text": `${settings?.text_size ?? 13}px` } as React.CSSProperties}>
      <div ref={outline} className="outline-mark" />
      <div ref={drop} className="drop" data-on={step?.action === "drag" && !!step.to} />
      <Pointer ref={pointer} className="pointer" shape={settings?.pointer_shape} />
      <div ref={bubble} className="bubble" role="status">
        {step?.part && <p className="bubble-part">Part {step.part.number} of {step.part.total}: {step.part.title}</p>}
        <p className="bubble-say">{step?.say}</p>
        {step?.why && <p className="bubble-why">{step.why}</p>}
        {level === "area" && <p className="bubble-note">It should be around here, but I can’t pick it out exactly.</p>}
      </div>
    </div>
  );
}
