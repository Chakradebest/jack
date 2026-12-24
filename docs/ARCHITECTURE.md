# Architecture

## The short version

Jack is one Windows app with two halves:

- **The face**: what you see. Built like a web page, with React and TypeScript.
- **The engine**: hears, sees, remembers and controls permissions. Built in Rust.

A separate program, **Ollama**, runs the AI models. You already have it.

```
 You: voice, keyboard, screen
        |
+-------v-------------------------- Jack (one app) ------------------+
|  FACE (React + TypeScript)                                         |
|  Orb  |  Main window  |  Drawing overlay                           |
|-------------------------- message bridge --------------------------|
|  ENGINE (Rust)                                                     |
|                                                                    |
|  Voice          Screen          Guide          Learning            |
|  wake, hear,    layers A, B, C  find, draw,    lessons, review,    |
|  speak          = screen map    check steps    progress            |
|                                                                    |
|  Conversation manager  --->  Model router                          |
|                                                                    |
|  Agents and tools   --->  PERMISSION BROKER  ---> Windows, files,  |
|                           (every action passes)   apps, internet   |
|                                                                    |
|  Storage: SQLite database      Privacy and activity log            |
+-----------------------|--------------------------------------------+
                        |
               Ollama (local AI models on the GPU)
```

## Main decisions

### 1. App framework: Tauri 2

*A framework is a ready-made base that handles windows, installers and so on.*

| Option | For | Against |
|---|---|---|
| **Tauri 2 (chosen)** | Uses the web engine already in Windows, so it's small; Rust gives direct access to Windows, audio and capture; has a built-in permission system | Rust is hard for beginners; needs about 2 extra installs |
| Electron | Easiest to learn; huge community; you already have Node | Carries its own browser, so uses more memory; needs extra native modules for this app |
| .NET / WinUI | Most natural fit for Windows | Harder to reach the visual style you want; fewer AI examples |

Jack runs all day beside After Effects, so low memory use and close Windows access matter most.

**The honest downside is Rust.** My plan: you learn TypeScript first, since most visible features live there. I write the Rust in small modules and explain each one. If Rust proves too painful by the end of Phase 2, Electron remains possible because the face could be kept.

### 2. Voice: one offline library, sherpa-onnx

It does wake word, speech recognition and speech in one package, with an official Rust version. Its wake-word feature takes the phrase as text, so "Hey Jack" needs no training. If accuracy is poor, the fallback is training a custom LiveKit WakeWord model.

### 3. Universal vision first, integrations second

Jack must help with any app you can see, even one with no API, plugin or accessibility support. Three layers work together:

- **A. Ask Windows** for the app's controls (UI Automation).
- **B. Look** at the picture with OCR, an icon detector and vision models.
- **C. Track coordinates**, so a visible target can be marked even when it has no name.

They feed one shared **screen map** of windows, regions, elements and how they relate. A separate **grounding** process finds and verifies targets. The chat model can name a target but can't supply coordinates. Before pointing, Jack compares independent evidence and looks again. If the evidence disagrees, it marks an area or uses words instead.

App connections such as Photoshop scripting plug in on top. Removing one must never break basic teaching. The full design is in [Universal visual intelligence](UNIVERSAL_VISUAL_INTELLIGENCE.md).

The open-source Clicky, by comparison, relies on a vision model alone, with no check.

### 4. Permission broker

Every action that touches the outside world passes through one gate. The AI can *request*; only the broker can *allow*. The AI cannot change the broker's rules. This is ordinary code, not an instruction to the model, because a model can be tricked and code can't be talked round.

### 5. Storage: SQLite

A complete database in one file, with no server. It holds conversations, memories, lessons, settings and logs. The sqlite-vec extension adds search by meaning. Any secrets go to Windows Credential Manager instead.

### 6. Models are replaceable

The engine talks to a "model provider" interface, not to Ollama directly. LM Studio or anything OpenAI-compatible can be added by writing one adapter. Voice and search work the same way.

## Model router

*It decides which model answers.* It starts as simple, readable rules:

| Situation | Goes to |
|---|---|
| Normal chat or a screenshot | Daily model |
| "Find this control" | Locator model |
| Hard text or coding, and enough free GPU memory | Larger model |
| Creative app using a lot of GPU memory | Small model |
| You picked a model | Always that one |

## Three windows

| Window | Behaviour |
|---|---|
| Orb | Always on top, small, never steals the keyboard |
| Main | A normal window |
| Overlay | Transparent, full screen, clicks pass through it. It only draws, so it never needs clicks. Hidden from Jack's own screenshots. |

## Example: "What does this button do?"

1. Wake word fires; the orb shows Listening.
2. Speech becomes text, on the laptop.
3. The broker checks screen permission; the orb shows "Looking at Photoshop".
4. The window is captured. Windows' control list and what Jack sees are merged into the screen map.
5. The router sends your question, the picture and the map to the daily model.
6. The answer streams back. Jack speaks sentence one while the rest is written.
7. The picture is discarded and the log notes "Looked at Photoshop, 14:02".

## Planned folders

```
Jack/
  docs/              planning documents
  src/               the face (React + TypeScript)
  src-tauri/src/     the engine (Rust)
    voice/  screen/  grounding/  guide/  models/  memory/
    learning/  agents/  permissions/  storage/
  courses/           lesson files
  skills/            optional per-app knowledge
```

## Sources

[Tauri requirements](https://tauri.app/start/prerequisites/) · [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) and its [keyword spotting docs](https://k2-fsa.github.io/sherpa/onnx/kws/index.html) · [Windows UI Automation](https://learn.microsoft.com/en-us/windows/win32/winauto/entry-uiauto-win32) · [Hiding a window from capture](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) · [sqlite-vec](https://github.com/asg017/sqlite-vec)
