# Developing Jack

Where each part stands, and how to work on it. For what Jack is, see the [README](../README.md).

**Status: early app, version 0.1.** Press **Ctrl + Alt + J** to type, hold it to talk, or say "Hey Jack". **Ctrl + Alt + Backspace** stops everything.

| Ability | Status |
|---|---|
| Teaching a task step by step with the on-screen pointer | Tested: 16 kinds of task in real Blender, a practice app without a guide, and one lesson in DaVinci Resolve Free (before the new guides) |
| Deciding between teaching, answering and asking again | Tested with six kinds of request |
| "Hey Jack", talking, offline voice | Tested with computer voices; not yet with a real person or microphone |
| Dictation into any app | Typing tested; not yet with a real microphone |
| Web lookup | Tested; free search is sometimes refused. Google Search with a key: built, not tested |
| 77 themes, two kinds of Liquid Glass, 20 characters, 24 colours, 22 app icons | Tested |
| Installer, first download, Full and Light AI | See the results |
| Voice with feelings and effects, your own name for Jack | Tested with computer voices |
| Linux (X11) | Tested in a virtual Ubuntu, not on a real PC |
| Mac | Installs and opens on a real Mac (GitHub's). No lesson has been tried there |
| Freeing the graphics card after each use | Tested |
| Online AI, Gemini voice, ElevenLabs voice | Built; not tested, because that needs your keys |
| Pause, moving windows, several monitors | Built; not tested |
| Planning whole projects, part by part | Tested: a table built from start to joined in real Blender. For Onshape only the plan and the first step, on a page of our own |
| Noticing by itself that a step is done | Tested in Blender with drawing, typing and shortcuts. On Mac and Linux it looks every 2 seconds, not tested |
| Never repeating what failed | Tested in Blender |
| Built-in guides for 14 apps | Tested in Blender; first steps in Windows Settings; KiCad's names checked against KiCad 10; the others untested |
| Learn: courses with progress, for six apps or any subject | Tested |
| Memory: remember, change, copy, forget | Tested |
| Opening apps by name, and adding your own app guides | Tested; guides only with a made-up app |
| Agents that click for you, routines, connected apps, drawings beyond the pointer | Designed only |

## How development works

This repository is the one source. A PC holds only a small copy of it (a few MB) while working, and the finished app.

1. **Get the newest version:** `git pull`. On a new PC: `gh repo clone Chakradebest/jack`, then `node scripts/set-up.mjs` once.
2. **Get the parts:** `npm ci` and `node scripts/get-engine.mjs`. Both reuse what was downloaded before.
3. **Change and test** (see below).
4. **Save:** `git add -A`, `git commit -m "what changed"`, `git push`. Every commit is first checked for private things.
5. **Build:** `gh workflow run Installers -f only=windows`, or without `-f` for all three systems. GitHub's computers run the checks and make the installers, so nothing is left behind here.
6. **Update the Jack on this PC:** `node scripts/update-my-jack.mjs`.
7. **Clean up** after testing here: delete `src-tauri/target`, `node_modules`, `dist` and `models`. The first grows to 40 GB and more if it is left alone.

| To do this | Command |
|---|---|
| Work on Jack with live updates | `npm run tauri dev` |
| Test the interface | `npm test` |
| Test the engine | `cargo test`, inside `src-tauri` |
| Test the whole app | `npx tauri build --debug --no-bundle`, then `node tests/app.mjs`, `learn.mjs`, `dock.mjs`, `brain.mjs`, `lesson.mjs`, `blender.mjs`, `project.mjs`, `rethink.mjs` or `website.mjs`, one at a time. They run beside your own Jack, but their windows do appear on the screen |

The whole-app tests need the AI and voice files in `models/`. On this PC, link them from the installed app, which takes no extra space: in Git Bash, `mkdir -p models && cp -rl "versions/Jack app/models/ai" "versions/Jack app/models/voice" models/`. Delete `models/` again afterwards; the app keeps its files. They are too large for Git, about 11 GB, and Jack downloads them itself from pinned addresses, checking each file's fingerprint: see `src-tauri/src/setup.rs`.

**Never run the tests with the finished app.** Only a test build (`--debug`) uses a separate, empty data folder. The finished one always uses the person's real chats and settings.

**On this PC,** `versions/Jack app` is the app in daily use. It is not in Git, so never delete it or its `models` folder.

**No keys are needed.** Keys for an online AI or voice are typed into Jack's settings and kept by the operating system. `.mcp.json` lists optional design tools for Claude Code; one reads the variable `TWENTY_FIRST_API_KEY`.

### Make a release

1. Run step 5 for all systems and download the installers from the finished run.
2. Try them, with [the Mac steps](MAC_TEST.md) on a Mac.
3. `gh release create v0.x.0 <installers> --prerelease --notes-file docs/RELEASE_NOTES.md`

Jack's AI runs in a helper program (llama.cpp) that exists only while Jack is thinking.

## Read in this order

1. [Product vision](PRODUCT_VISION.md): what Jack is and isn't
2. [Development roadmap](DEVELOPMENT_ROADMAP.md): what gets built, in what order
3. [Universal visual intelligence](UNIVERSAL_VISUAL_INTELLIGENCE.md): how Jack helps in any visible app
4. [Architecture](ARCHITECTURE.md): how the pieces fit, in plain language
5. [Model selection](MODEL_SELECTION.md): which AI models suit this laptop
6. [Technical feasibility](TECHNICAL_FEASIBILITY.md): what is easy, hard or risky

## Reference

- [Experiment results](EXPERIMENT_RESULTS.md)
- [Design rules](../DESIGN.md)
- [Product specification](JACK_PRODUCT_SPECIFICATION.md)
- [Security and privacy](SECURITY_AND_PRIVACY.md)
- [Feature comparison](FEATURE_COMPARISON.md)
- [HeyClicky research](HEYCLICKY_PRODUCT_RESEARCH.md)
- [Capability inventory](PUBLIC_CAPABILITY_INVENTORY.md)
- [User experience analysis](USER_EXPERIENCE_ANALYSIS.md)
- [Clicky codebase analysis](CLICKY_CODEBASE_ANALYSIS.md)
- [Copyright and licence review](COPYRIGHT_AND_LICENSE_REVIEW.md)

## Honest status words

Every feature is described as **designed**, **prototyped**, **implemented**, **tested** or **working reliably**. The table above says where each one stands.
