const KEYS = [
  ["Tap Ctrl + Alt + J", "Type a question"],
  ["Hold Ctrl + Alt + J", "Talk, then let go"],
  ["Hold Ctrl + Alt + D", "Dictate into the app you’re using"],
  ["Esc", "Close Jack’s bar, or end the lesson while the bar is selected"],
  ["Ctrl + Alt + Backspace", "Stop everything at once"],
];
const QUESTIONS = [
  ["How do I learn an app?", "Click the app first, then say “Hey Jack, show me how to add a title”. Jack’s pointer shows you what to click. You click it, and Jack shows the next step."],
  ["Can Jack teach me from the beginning?", "Yes. Open Learn at the top. There are courses for Blender, Resolve, Photoshop, After Effects, Premiere and Godot, and Jack can make one about any other subject."],
  ["Can Jack remember things about me?", "Say “Hey Jack, remember that…”. Everything it remembers is listed under Memory, where you can change or delete it."],
  ["How do I close Jack?", "Click the X on the bar, or click Jack’s icon by the clock again. To close Jack completely, right-click that icon and choose Quit Jack."],
  ["I can’t find Jack’s icon", "On Windows it may hide under the ^ arrow by the clock. Drag it out once and it stays. On a Mac and on Linux it is at the top of the screen."],
  ["Jack doesn’t hear me", "A grey icon means the microphone is off. Turn it on in Settings, and check in your system’s privacy settings that Jack may use the microphone."],
  ["Jack pointed at the wrong thing", "Click the round arrow on the bar, or say “that’s wrong”. Jack looks again and suggests something else."],
  ["Jack is too slow, or not smart enough", "In Settings, under AI, you can download the Light AI, which is easier on your computer, or the Full one, which is smarter. An online AI needs neither."],
  ["The voice doesn’t sound natural", "In Settings, under Voice, choose Google Gemini or ElevenLabs and add your key. Both are online and may charge you."],
  ["What does Jack see and keep?", "Jack looks at one window, and only while answering or teaching. Pictures and sound are never saved. You can name apps it must never look at in Settings."],
];

export function HelpPage() {
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-2xl px-6 py-7">
        <h2 className="mb-2">Keys</h2>
        <dl className="border-b border-line pb-6">
          {KEYS.map(([keys, use]) => (
            <div key={keys} className="flex gap-6 py-1.5">
              <dt className="w-52 shrink-0 font-semibold">{keys}</dt>
              <dd className="text-soft">{use}</dd>
            </div>
          ))}
        </dl>
        {QUESTIONS.map(([question, answer]) => (
          <section key={question} className="border-b border-line py-4">
            <h2>{question}</h2>
            <p className="mt-1 max-w-[62ch] text-soft">{answer}</p>
          </section>
        ))}
      </div>
    </main>
  );
}
