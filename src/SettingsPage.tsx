import { listen } from "@tauri-apps/api/event";
import { Plus } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { engine, gigabytes, on, type KeyName, type Settings, type Snapshot } from "./engine";
import { drawIcon, STYLES } from "./icon";
import { jackColours, Pointer } from "./Pointer";
import { EDITIONS } from "./SetupPage";
import { SHAPES } from "./shapes";
import { GROUPS, themeColours } from "./themes";

type Change = (key: string, value: string | boolean) => void;

export const COLOURS = [
  ["#ff7a1a", "Tangerine"], ["#ff5c35", "Papaya"], ["#ef3e36", "Poppy"], ["#ff4f6d", "Coral"], ["#ff8fa3", "Peony"], ["#f45bb5", "Orchid"],
  ["#d6409f", "Fuchsia"], ["#a855f7", "Violet"], ["#7a5cff", "Iris"], ["#b9a5ff", "Lavender"], ["#4655e8", "Cobalt"], ["#0a6cff", "Azure"],
  ["#4cb2ff", "Sky"], ["#14b8d4", "Lagoon"], ["#0f9d94", "Teal"], ["#5ce0c0", "Mint"], ["#12b886", "Emerald"], ["#3f8f3a", "Fern"],
  ["#7cc142", "Lime"], ["#d8e04a", "Citrus"], ["#ffd23f", "Sunflower"], ["#ffb020", "Honey"], ["#9a6a43", "Hazel"], ["#2b3140", "Graphite"],
];
/** Kokoro's English voices, most natural first in each group. The number is its place in the file. */
const VOICES = [
  ["16", "Michael, American"], ["14", "Fenrir, American"], ["18", "Puck, American"], ["12", "Echo, American"], ["17", "Onyx, American"],
  ["26", "George, British"], ["25", "Fable, British"], ["24", "Daniel, British"], ["27", "Lewis, British"],
  ["3", "Heart, American"], ["2", "Bella, American"], ["6", "Nicole, American, whispery"], ["1", "Aoede, American"], ["5", "Kore, American"],
  ["9", "Sarah, American"], ["7", "Nova, American"], ["21", "Emma, British"], ["22", "Isabella, British"], ["20", "Alice, British"],
];
const GOOGLE_VOICES = [
  ["Charon", "Charon, calm"], ["Puck", "Puck, upbeat"], ["Orus", "Orus, firm"], ["Fenrir", "Fenrir, lively"],
  ["Kore", "Kore, clear"], ["Aoede", "Aoede, breezy"], ["Leda", "Leda, youthful"], ["Zephyr", "Zephyr, bright"],
];
/** Name, address, and an example of a model that can see pictures. */
const SERVICES = [
  ["Google Gemini", "https://generativelanguage.googleapis.com/v1beta/openai", "gemini-3.6-flash"],
  ["OpenRouter", "https://openrouter.ai/api/v1", "provider/model-name"],
  ["Hack Club AI", "https://ai.hackclub.com/proxy/v1", "provider/model-name"],
];

export function SettingsPage(props: {
  data: Snapshot;
  busy: boolean;
  onChange: Change;
  onClearActivity: () => void;
}) {
  const { settings: s, status, activity } = props.data;
  const { onChange } = props;
  const online = s.ai === "online";
  const [own, setOwn] = useState(false);
  useEffect(() => void engine.ownVoice().then(setOwn), []);
  const service = SERVICES.find(([, address]) => address === s.online_address);
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-2xl px-6 py-7">
        <Section title="Your Jack">
          <Sample settings={s} />
          {GROUPS.map((group) => (
            <Choices key={group.name} label={`Theme: ${group.name}`}>
              {Object.entries(group.themes).map(([id, theme]) => {
                const [name, ground, ink, primary, frame = ground] = theme;
                return (
                  <label key={id} className="choice theme" style={{ background: `linear-gradient(${frame} 0 34%, ${ground} 0)`, color: ink, boxShadow: `inset 0 0 0 1px ${themeColours(theme).line}` }}>
                    <input type="radio" name="theme" checked={s.theme === id} onChange={() => onChange("theme", id)} />
                    <i style={{ background: primary }} />
                    {name}
                  </label>
                );
              })}
            </Choices>
          ))}
          <Choices label="Character">
            {Object.entries(SHAPES).map(([id, { name }]) => (
              <label key={id} className="choice" title={name} style={jackColours(s)}>
                <input type="radio" name="character" aria-label={name} checked={s.pointer_shape === id} onChange={() => onChange("pointer_shape", id)} />
                <Pointer shape={id} />
              </label>
            ))}
          </Choices>
          <Choices label="Colour" loose>
            {COLOURS.map(([colour, name]) => (
              <input key={colour} type="radio" name="colour" className="swatch" style={{ background: colour }} aria-label={name} title={name}
                checked={s.pointer_colour === colour} onChange={() => onChange("pointer_colour", colour)} />
            ))}
            <AnyColour value={s.pointer_colour} own={!COLOURS.some(([c]) => c === s.pointer_colour)} onChange={onChange} />
          </Choices>
          <Choices label="App icon">
            {Object.entries(STYLES).map(([id, { name }]) => (
              <label key={id} className="choice" title={name}>
                <input type="radio" name="icon" aria-label={name} checked={s.icon_style === id} onChange={() => onChange("icon_style", id)} />
                <img src={drawIcon({ ...s, icon_style: id }, 64).toDataURL()} alt="" width="30" height="30" />
              </label>
            ))}
          </Choices>
          <Name settings={s} onChange={onChange} />
          <Pick label="Personality" name="manner" settings={s} onChange={onChange}
            options={[["calm", "Calm and warm"], ["cheerful", "Cheerful"], ["witty", "A little witty"], ["direct", "Straight to the point"]]} />
          <Slide label="Pointer size" name="pointer_size" settings={s} onChange={onChange} min={0.7} max={2.5} step={0.1} />
          <Slide label="Pointer speed" name="pointer_speed" settings={s} onChange={onChange} min={0.5} max={2} step={0.1} />
          <Slide label="Text size" name="text_size" settings={s} onChange={onChange} min={10} max={22} step={1} unit=" px" />
          <Pick label="Text length" name="text_length" settings={s} onChange={onChange}
            options={[["action", "Only what to click"], ["short", "Add a few words of why"], ["detailed", "Explain properly"]]} />
        </Section>

        <Section title="Voice">
          <Toggle label="Speak out loud" name="speak" settings={s} onChange={onChange} />
          <Pick label="Feeling" name="voice_mood" settings={s} onChange={onChange}
            options={[["auto", "Follows what is said"], ["calm", "Always calm"], ["cheerful", "Always cheerful"], ["gentle", "Always gentle"], ["excited", "Always excited"], ["serious", "Always serious"], ["curious", "Always curious"]]} />
          <Pick label="Sound" name="voice_effect" settings={s} onChange={onChange}
            options={[["studio", "Studio, clear and close"], ["warm", "Warm"], ["room", "In a room"], ["hall", "In a hall"], ["dream", "Dreamy"], ["radio", "Radio"], ["robot", "Robot"], ["none", "Untouched"]]} />
          <Slide label="Pitch" name="voice_pitch" settings={s} onChange={onChange} min={0.8} max={1.25} step={0.01} />
          <Pick label="Voice from" name="voice_from" settings={s} onChange={onChange}
            options={[["google", "Google Gemini, most natural"], ["elevenlabs", "ElevenLabs, most natural"], ["kokoro", "This PC, offline and free"]]} />
          {s.voice_from === "google" ? (
            <>
              <Key name="google" label="Google AI key" />
              <Pick label="Voice" name="google_voice" settings={s} onChange={onChange} options={GOOGLE_VOICES} />
              <Note>
                Get a key at aistudio.google.com. The words Jack speaks are sent to Google, which has
                daily limits and may charge you. Without a key or internet, Jack uses the voice below.
              </Note>
            </>
          ) : null}
          {s.voice_from === "elevenlabs" ? (
            <>
              <Key name="voice" label="ElevenLabs key" />
              <Text label="Voice ID" name="elevenlabs_voice" settings={s} onChange={onChange} />
              <Note>
                The words Jack speaks are sent to ElevenLabs, which may charge you. Without internet,
                Jack uses the voice below.
              </Note>
            </>
          ) : null}
          <Pick label="Voice on this PC" name="voice" settings={s} onChange={onChange} options={own ? [["28", "Your own voice"], ...VOICES] : VOICES} />
          {s.voice !== "28" && <Pick label="Mix with a second voice" name="voice_blend" settings={s} onChange={onChange} options={[["-1", "No, just one"], ...VOICES]} />}
          {s.voice !== "28" && s.voice_blend !== "-1" && <Slide label="How much of it" name="voice_blend_share" settings={s} onChange={onChange} min={0.1} max={0.9} step={0.05} percent />}
          <Slide label="Speed" name="voice_speed" settings={s} onChange={onChange} min={0.7} max={1.5} step={0.05} />
          <Slide label="Volume" name="voice_volume" settings={s} onChange={onChange} min={0} max={1} step={0.05} percent />
          <Row label="">
            <button className="button" onClick={() => void engine.tryVoice()}>Hear this voice</button>
          </Row>
        </Section>

        <Section title="Microphone">
          <Toggle label="Microphone" name="microphone" settings={s} onChange={onChange}
            help="Off means closed, not just ignored. Sound is understood on this PC and never saved." />
          <Toggle label="Listen for “Hey Jack”" name="wake_word" settings={s} onChange={onChange}
            help="With this off, the microphone opens only while you hold a key." />
          <Note>Hold Ctrl+Alt+J to talk to Jack. Hold Ctrl+Alt+D to dictate: your words are typed into the app you’re using.</Note>
        </Section>

        <Section title="AI">
          <Pick label="Where Jack thinks" name="ai" settings={s} onChange={onChange} disabled={props.busy}
            options={[["local", "This PC"], ["online", "Online, leaves the GPU free"]]} />
          {online && (
            <>
              <Row label="Service">
                <select className="field" value={service?.[1] ?? ""} onChange={(e) => onChange("online_address", e.target.value)}>
                  <option value="">Other</option>
                  {SERVICES.map(([name, address]) => <option key={name} value={address}>{name}</option>)}
                </select>
              </Row>
              {!service && <Text label="Address" name="online_address" settings={s} onChange={onChange} placeholder="https://" />}
              <Text label="Model" name="online_model" settings={s} onChange={onChange} placeholder={`For example ${service?.[2] ?? "provider/model-name"}`} />
              <Key name="ai" label="Key" />
              <Note>
                Pictures of the window you’re learning, and your messages, go to this service. It may
                charge you. Pick a model that can see pictures. Without internet, Jack uses this PC.
              </Note>
            </>
          )}
          {status.problem && <Note>{status.problem}</Note>}
          {status.installed.length > 0 && (
            <Pick label="Model on this PC" name="model" settings={s} onChange={onChange} disabled={props.busy}
              options={status.installed.map((m) => [m.name, `${m.name}, ${gigabytes(m.size)}`])} />
          )}
          {EDITIONS.filter((e) => !status.installed.some((m) => m.name === e.model)).map((e) => (
            <GetEdition key={e.id} edition={e} busy={status.installing} />
          ))}
          <Toggle label="Keep the model ready" name="keep_ready" settings={s} onChange={onChange}
            help="Normally Jack leaves your graphics card a minute after its last answer, or at once when a game fills the screen. This keeps it loaded for 3 minutes, for quicker follow-ups." />
        </Section>

        <Section title="Privacy">
          <Text label="Never look at" name="block_list" settings={s} onChange={onChange} placeholder="Bitwarden, my bank" />
          <Note>App or window names, separated by commas. Pictures and sound are never saved. Conversations stay on this PC, unencrypted, until you delete them.</Note>
          <Toggle label="Look things up online" name="web" settings={s} onChange={onChange}
            help="Sends your question and the app’s name, never a picture. Uses Google Search if you saved a Google AI key, which is the most reliable. Otherwise DuckDuckGo, or Wikipedia when that refuses." />
          <Toggle label="Suggest what to ask next" name="suggest" settings={s} onChange={onChange} />
        </Section>

        <section className="py-6">
          <div className="flex items-center">
            <h2 className="flex-1">Activity</h2>
            <button className="button" disabled={!activity.length} onClick={props.onClearActivity}>Clear activity</button>
          </div>
          {activity.length ? (
            <table className="mt-3 w-full text-left">
              <thead className="text-xs text-soft">
                <tr className="border-b border-line">
                  <th className="py-1.5 font-normal">When</th>
                  <th className="font-normal">What Jack did</th>
                  <th className="font-normal">Approved by</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-line">
                {activity.map((a) => (
                  <tr key={a.id}>
                    <td className="py-2 pr-4 whitespace-nowrap text-soft tabular-nums">
                      {new Date(a.at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}
                    </td>
                    <td className="pr-4">{a.what}</td>
                    <td className="text-soft">{a.approved_by}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <p className="mt-1 text-soft">Every look, stop and deletion will be listed here.</p>
          )}
        </section>
      </div>
    </main>
  );
}

/** Shows the pointer and its words exactly as they will appear. */
function Sample({ settings: s }: { settings: Settings }) {
  const why = { action: "", short: "Your titles live here.", detailed: "This panel holds everything you can add to a clip, including titles and generators." }[s.text_length];
  return (
    <div className="sample" style={{ ...jackColours(s), "--text": `${s.text_size}px` } as React.CSSProperties}>
      <Pointer shape={s.pointer_shape} style={{ scale: s.pointer_size, transformOrigin: "3px 3px" }} />
      <div className="bubble">
        <p className="bubble-say">Click Effects</p>
        {why && <p className="bubble-why">{why}</p>}
      </div>
    </div>
  );
}

function Section(props: { title: string; children: React.ReactNode }) {
  return (
    <section className="border-b border-line py-6">
      <h2 className="mb-2">{props.title}</h2>
      {props.children}
    </section>
  );
}

function Row(props: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex min-h-10 items-center gap-6 py-1">
      <span className="flex-1">{props.label}</span>
      <span className="flex w-72 justify-end">{props.children}</span>
    </div>
  );
}

/** Many things to pick one from, under their label. */
function Choices(props: { label: string; loose?: boolean; children: React.ReactNode }) {
  return (
    <div role="radiogroup" aria-label={props.label} className="py-3">
      <p className="mb-2">{props.label}</p>
      <div className="choices" style={props.loose ? { gap: 12 } : undefined}>{props.children}</div>
    </div>
  );
}

const Note = (props: { children: React.ReactNode }) => (
  <p className="max-w-[60ch] pt-1 pb-2 text-[0.8125rem] text-soft">{props.children}</p>
);

/** The other size of Jack's AI, for people who want to switch later. */
function GetEdition(props: { edition: (typeof EDITIONS)[number]; busy: boolean }) {
  const { id, name, what } = props.edition;
  const [note, setNote] = useState("");
  useEffect(() => {
    const listening = listen<{ done: number; total: number }>("setup", (e) => setNote(`${Math.floor((e.payload.done / e.payload.total) * 100)}%`));
    return () => void listening.then((stop) => stop());
  }, []);
  return (
    <>
      <Row label={`${name} AI`}>
        <button className="button" disabled={props.busy} onClick={() => { setNote("Starting"); engine.setUp(id).catch((e) => setNote(String(e))); }}>
          Download the {name.toLowerCase()} AI
        </button>
      </Row>
      <Note>{note || what}</Note>
    </>
  );
}

/** Any colour at all. Saves when the picker closes, not on every movement inside it. */
function AnyColour(props: { value: string; own: boolean; onChange: Change }) {
  const input = useRef<HTMLInputElement>(null);
  const save = useRef(props.onChange);
  save.current = props.onChange;
  useEffect(() => {
    const picked = () => save.current("pointer_colour", input.current!.value);
    const it = input.current!;
    it.addEventListener("change", picked);
    return () => it.removeEventListener("change", picked);
  }, []);
  return (
    <label className="own-colour" data-on={props.own} style={props.own ? { background: props.value } : undefined} title="Your own colour">
      {!props.own && <Plus size={14} />}
      <input ref={input} type="color" defaultValue={props.value} aria-label="Your own colour" />
    </label>
  );
}

type Control = { label: string; name: string; settings: Settings; onChange: Change };

function Toggle(props: Control & { help?: string }) {
  return (
    <label className="flex items-start gap-6 py-2">
      <span className="flex-1">
        {props.label}
        {props.help && <span className="block max-w-[60ch] text-[0.8125rem] text-soft">{props.help}</span>}
      </span>
      <input type="checkbox" role="switch" checked={on(props.settings, props.name)} onChange={(e) => props.onChange(props.name, e.target.checked)} />
    </label>
  );
}

function Slide(props: Control & { min: number; max: number; step: number; unit?: string; percent?: boolean }) {
  const saved = props.settings[props.name];
  const [value, setValue] = useState(saved);
  useEffect(() => setValue(saved), [saved]);
  const shown = props.percent ? `${Math.round(Number(value) * 100)}%` : `${value}${props.unit ?? "×"}`;
  const save = () => value !== saved && props.onChange(props.name, value);
  return (
    <Row label={props.label}>
      <input type="range" className="flex-1" aria-label={props.label} aria-valuetext={shown} min={props.min} max={props.max} step={props.step}
        value={value} onChange={(e) => setValue(e.target.value)} onPointerUp={save} onKeyUp={save} onBlur={save} />
      <output className="w-14 text-right text-soft tabular-nums">{shown}</output>
    </Row>
  );
}

function Pick(props: Control & { options: string[][]; disabled?: boolean }) {
  return (
    <Row label={props.label}>
      <select className="field" aria-label={props.label} disabled={props.disabled} value={props.settings[props.name]} onChange={(e) => props.onChange(props.name, e.target.value)}>
        {props.options.map(([value, name]) => <option key={value} value={value}>{name}</option>)}
      </select>
    </Row>
  );
}

function Text(props: Control & { placeholder?: string }) {
  const saved = props.settings[props.name];
  return (
    <Row label={props.label}>
      <input key={saved} className="field" aria-label={props.label} placeholder={props.placeholder} defaultValue={saved}
        onBlur={(e) => e.target.value.trim() !== saved && props.onChange(props.name, e.target.value.trim())} />
    </Row>
  );
}

/** What to call Jack. The listener learns the new name by itself. */
function Name({ settings: s, onChange }: { settings: Settings; onChange: Change }) {
  const [draft, setDraft] = useState(s.name);
  useEffect(() => setDraft(s.name), [s.name]);
  const right = /^[A-Za-z]{2,14}$/.test(draft);
  const save = () => right && draft !== s.name && onChange("name", draft[0].toUpperCase() + draft.slice(1));
  return (
    <>
      <Row label="Name">
        <input className="field" aria-label="Name" maxLength={14} value={draft} onChange={(e) => setDraft(e.target.value.trim())} onBlur={save} onKeyDown={(e) => e.key === "Enter" && save()} />
      </Row>
      <Note>{right ? `Say “Hey ${draft}” to call it. Names of two or three clear syllables are heard best.` : "Use 2 to 14 plain letters, without spaces."}</Note>
    </>
  );
}

/** A key can be added or removed, but never shown again. */
function Key(props: { name: KeyName; label: string }) {
  const [saved, setSaved] = useState<boolean | null>(null);
  const [draft, setDraft] = useState("");
  const [problem, setProblem] = useState("");
  const check = () => void engine.hasKey(props.name).then(setSaved);
  useEffect(check, [props.name]);
  const save = (key: string) =>
    engine.saveKey(props.name, key).then(() => { setDraft(""); setProblem(""); check(); }, (e) => setProblem(String(e)));
  return (
    <>
      <Row label={props.label}>
        {saved ? (
          <button className="button" onClick={() => void save("")}>Remove saved key</button>
        ) : (
          <form className="flex w-full gap-2" onSubmit={(e) => { e.preventDefault(); void save(draft); }}>
            <input type="password" autoComplete="off" className="field" aria-label={props.label} value={draft} onChange={(e) => setDraft(e.target.value)} />
            <button className="button" disabled={!draft.trim()}>Save key</button>
          </form>
        )}
      </Row>
      <Note>{problem || (saved ? "Saved in your system’s password store." : "Kept in your system’s password store, never in Jack’s files.")}</Note>
    </>
  );
}
