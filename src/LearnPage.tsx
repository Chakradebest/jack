import { listen } from "@tauri-apps/api/event";
import { ArrowRight, Check, Circle, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { engine, type ApprovalRequest, type Course } from "./engine";

const lessons = (course: Course) => course.parts.flatMap(([, all]) => all);
/** The first lesson that isn't done yet. */
export const nextLesson = (course: Course) => lessons(course).find((l) => !course.done.includes(l));
export const doneSoFar = (course: Course) => lessons(course).filter((l) => course.done.includes(l)).length;

/** What Jack is asked when a lesson isn't about an app. */
export const lessonRequest = (course: string, lesson: string) =>
  `Teach me this lesson from my course on ${course}: “${lesson}”. Explain it simply, show me one example, then give me one small exercise. Wait for my answer, then tell me what was right and what to fix.`;

type Props = {
  busy: boolean;
  attempt: (work: Promise<unknown>) => Promise<unknown>;
  onAsk: (request: ApprovalRequest) => void;
  onTeach: (text: string) => void;
  /** Changes whenever something was deleted, so the list is read again. */
  changed: number;
};

export function LearnPage({ busy, attempt, onAsk, onTeach, changed }: Props) {
  const [courses, setCourses] = useState<Course[]>([]);
  const [chosen, setChosen] = useState<string>();
  const [subject, setSubject] = useState("");
  const [making, setMaking] = useState(false);

  const read = useCallback(() => attempt(engine.courses().then(setCourses)), [attempt]);
  useEffect(() => void read(), [read, changed]);
  useEffect(() => {
    const learned = listen("learned", read);
    return () => void learned.then((stop) => stop());
  }, [read]);

  async function make() {
    setMaking(true);
    await attempt(engine.makeCourse(subject.trim()).then((id) => { setChosen(id); setSubject(""); return read(); }));
    setMaking(false);
  }
  const start = (course: Course, lesson: string) =>
    course.app ? void attempt(engine.startLesson(course.id, lesson)) : onTeach(lessonRequest(course.name, lesson));

  const course = courses.find((c) => c.id === chosen) ?? courses[0];
  const next = course && nextLesson(course);
  return (
    <main className="flex min-h-0 flex-1">
      <nav aria-label="Courses" className="flex w-64 shrink-0 flex-col border-r border-line">
        <form className="border-b border-line p-3" onSubmit={(e) => { e.preventDefault(); void make(); }}>
          <label className="text-xs text-soft" htmlFor="subject">Learn anything</label>
          <div className="mt-1.5 flex gap-2">
            <input id="subject" className="field min-w-0" placeholder="Spanish, chess, algebra…" maxLength={200} value={subject} disabled={making} onChange={(e) => setSubject(e.target.value)} />
            <button className="icon send" aria-label="Make a course" title="Make a course" disabled={making || busy || subject.trim().length < 2}><ArrowRight /></button>
          </div>
          {making && <p role="status" className="mt-2 text-xs text-soft">Planning your course…</p>}
        </form>
        <ul className="min-h-0 flex-1 overflow-y-auto p-2">
          {courses.map((c) => (
            <li key={c.id}>
              <button className="row flex w-full items-baseline gap-3" aria-current={c.id === course?.id} onClick={() => setChosen(c.id)}>
                <span className="min-w-0 flex-1 truncate">{c.name}</span>
                <span className="text-xs tabular-nums text-soft">{doneSoFar(c)} of {lessons(c).length}</span>
              </button>
            </li>
          ))}
        </ul>
        <button className="row m-2 text-xs" onClick={() => void attempt(engine.openGuides())}>Teach Jack another app…</button>
      </nav>

      {course && (
        <div className="min-h-0 flex-1 overflow-y-auto">
          <div className="mx-auto max-w-2xl px-6 py-7">
            <div className="flex items-start gap-3">
              <div className="min-w-0 flex-1">
                <h2 className="text-xl">{course.name}</h2>
                <p className="mt-1 text-soft">
                  {course.app
                    ? `Open ${course.name} first. Jack points at each thing to click, and you do it yourself.`
                    : "Jack explains, gives you something to try, and looks at your answer. Tick a lesson when you’ve got it."}
                </p>
              </div>
              {!course.app && (
                <button className="icon" aria-label={`Delete ${course.name}`} title="Delete this course" onClick={() => void attempt(engine.requestDeleteCourse(course.id).then(onAsk))}><Trash2 /></button>
              )}
            </div>
            <progress className="mt-5 w-full" aria-label="Lessons done" value={doneSoFar(course)} max={lessons(course).length} />
            {next ? (
              <button className="button send mt-5" disabled={busy} onClick={() => start(course, next)}>
                {doneSoFar(course) ? "Continue" : "Start"}: {next}
              </button>
            ) : (
              <p className="mt-5">You finished every lesson. Now make something of your own.</p>
            )}
            {course.parts.map(([part, all]) => (
              <section key={part} className="mt-8">
                <h3 className="border-b border-line pb-2 text-soft">{part}</h3>
                <ul>
                  {all.map((lesson) => {
                    const done = course.done.includes(lesson);
                    return (
                      <li key={lesson} className="lesson flex items-center gap-2 border-b border-line py-1.5">
                        <button className="icon" role="checkbox" aria-checked={done} aria-label={`Done: ${lesson}`} title={done ? "Mark as not done" : "Mark as done"}
                          onClick={() => void attempt(engine.setLearned(course.id, lesson, !done).then(read))}>
                          {done ? <Check className="text-action" /> : <Circle />}
                        </button>
                        <span className={`min-w-0 flex-1 ${done ? "text-soft" : ""}`}>{lesson}</span>
                        <button className="button" disabled={busy} aria-label={`${done ? "Again" : "Start"}: ${lesson}`} onClick={() => start(course, lesson)}>{done ? "Again" : "Start"}</button>
                      </li>
                    );
                  })}
                </ul>
              </section>
            ))}
          </div>
        </div>
      )}
    </main>
  );
}
