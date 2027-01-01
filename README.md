# Jack

A desktop teacher for Windows. Say **"Hey Jack"**, ask how to do something in the app you're using, and Jack's own pointer shows you what to click, one step at a time. You do the clicking, so you learn it.

Jack looks at the screen the way you do. It needs no plugin or special support from the app it teaches.

**Status: early (0.1).** Best tested on Windows 11. Linux works on desktops with X11. The Mac version is new and needs testers.

## What it does

- **Teaches on screen.** Finds the real button, points at it, waits for you to click, then looks again.
- **Plans whole projects.** Ask for a knob, a table or a circuit board, and Jack plans all the parts first, with real sizes, then leads you through them one by one.
- **Watches for itself.** Drawing, typing and shortcuts count too: Jack sees when a step is done and goes on. You never have to say so.
- **Lets you talk.** Explain what you want for minutes, with pauses to think. Your words appear as you speak.
- **Listens before it starts.** For a bigger job it shows what it heard and the plan with your sizes in it. Add or change anything, then say “start”.
- **Cleans up mistakes.** If a step goes wrong, it says what was left behind and how to undo it, then weighs other ways.
- **Goes at your pace.** It explains each step in detail. Ask a question in the middle, or say “too fast” to see the last step again.
- **Never goes back to what failed.** If a way doesn't work, it finds a really different one.
- **Knows popular apps.** Short built-in guides for Onshape, KiCad, Blender, DaVinci Resolve, Photoshop, After Effects, Premiere, Figma, Godot, Windows Settings and File Explorer. Add your own as a plain text file. Any other app is taught from what's on the screen.
- **Courses.** Step-by-step paths for six creative apps, with progress. Name any other subject, and Jack makes a course for it.
- **Remembers only what you ask it to**, in a list you can change, copy and delete.
- **Doesn't bluff.** If it can't find something for certain, it says so instead of pointing at a guess.
- **Runs on your PC.** Thinking, hearing and speaking all work offline and free. Online AI and voices are optional and use your own key.
- **Frees your graphics card** a minute after its last answer, or as soon as a game fills the screen (Windows).
- **Speaks with feeling.** Gentle while explaining, excited when you succeed. Eight sound effects, voices you can mix, and your own: see [Your own voice](docs/OWN_VOICE.md).
- **Dictation.** Hold Ctrl+Alt+D and your words are typed into any app.
- **Yours to style.** 20 characters, 77 themes with Liquid Glass, 22 app icons, any colour, and a name of your choice.

| Keys | |
|---|---|
| Tap **Ctrl+Alt+J** | Type a question |
| Hold **Ctrl+Alt+J** | Talk |
| Hold **Ctrl+Alt+D** | Dictate into the app you're using |
| **Ctrl+Alt+Backspace** | Stop everything |

## Install it

1. Go to **Releases** on the right of this page and download `Jack-windows-setup.exe`.
2. Open it. Windows may say it protected your PC, because Jack isn't signed by a paid certificate. Choose **More info**, then **Run anyway**.
3. Jack opens and asks for one choice, then downloads its AI and voice once:

| Version | Download | Good for |
|---|---|---|
| **Full** | 7.4 GB | A graphics card with 8 GB of memory or more |
| **Light** | 4.2 GB | Smaller computers. Makes more mistakes |

**Linux:** download the `.deb` file and open it with your software centre, or run `sudo apt install ./Jack*.deb`. Jack needs an X11 session, sometimes called Xorg. On Wayland it can only see some windows.

**Mac (Apple chips):** open the `.dmg`, drag Jack to Applications, then allow it under System Settings, Privacy & Security. It installs and opens, but nobody has taken a lesson on a Mac yet.

## Build it yourself

You need [Node.js](https://nodejs.org) 22 or newer, [Rust](https://rustup.rs) and on Windows the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). On Linux, see `.github/workflows/installers.yml` for the packages.

```powershell
npm ci
node scripts/get-engine.mjs
npx tauri build
```

The installer is then in `src-tauri/target/release/bundle/nsis`.

## Test it

```powershell
npm test
cd src-tauri; cargo test
```

`tests/` also drives the real app. Build with `npx tauri build --debug --no-bundle`, then run `node tests/app.mjs` or `node tests/lesson.mjs`, or `node tests/blender.mjs` with Blender 5.0 installed. The lesson test needs Python with Tk.

[How development works](docs/DEVELOPMENT.md) covers the rest: building with GitHub, releases, and the status of every part.

## Privacy

- A window is looked at only while Jack answers or teaches you. Pictures stay in memory and are never saved.
- Sound is understood on your PC and never saved. The icon by the clock turns grey when the microphone is closed.
- If "Look things up online" is on, your question and the app's name go to a search service. Never a picture.
- If you choose an online AI, pictures of the window you're learning go to that service.
- Keys are kept in Windows Credential Manager.
- What you ask Jack to remember stays on your PC. If you choose an online AI, it is sent along with your questions.
- Saved conversations, memories and courses are stored on your PC without encryption.

## Known limits

- Tested most in Blender (16 kinds of task) and a practice app, plus one full lesson in DaVinci Resolve. The guides for other apps were written from knowledge of those apps and not yet tested in them.
- "Hey Jack" was tuned with computer-made voices.
- On Mac and Linux, Jack finds buttons by reading them. On Windows it can also ask the system.
- Windows permission prompts, the lock screen and protected video can't be seen by any app like this.
- Free web search without a key is sometimes refused. A Google AI key makes it reliable.

## Licence

Jack is free to use, change and share under the [MIT licence](LICENSE). Parts made by others keep their own licences, listed in [THIRD_PARTY.md](THIRD_PARTY.md).
