# Development roadmap

## How each phase works

1. I explain the goal and the new ideas in plain language.
2. We build in small steps, each one runnable.
3. I test it, then you try it.
4. It must meet its "Done when" list before we move on.
5. Documents are updated and the work is saved in Git.

I haven't given dates. They depend on how much time you have, how the experiments go and how deeply you want to learn each part. After Phase 2 there will be real progress to base an estimate on.

## Changes to your original order

| Change | Why |
|---|---|
| Add **Phase 1.5: experiments** | Universal vision is the foundation, so it is tested on unrelated apps before anything is built on it |
| Permission broker, emergency stop and log start in **Phase 2** | Adding safety later is harder and riskier |
| Memory storage starts in **Phase 3** | Chat history needs it. Phase 8 then adds the smart parts. |
| Phase 5 and 6 are **universal**; app connections wait until **Phase 11** | Your requirement: no app needs an integration for basic help. This replaces my earlier idea of connecting Photoshop in Phase 6. |
| Finding and reading official documentation comes with **Phase 7** | Teaching unfamiliar apps needs it. Full web research stays in Phase 9. |

## The first version worth using: end of Phase 5

You say "Hey Jack, what does this do?", it looks at whatever app is in front and answers aloud, fully offline. Everything after that builds on it.

## Phases

### Phase 1: Research and architecture (*complete*)
These documents.

### Phase 1.5: Setup and experiments
- **Part A, universal vision:** S3 (reading any app), S7 (understanding panels and relationships), S4 (locating controls) and S5 (staying accurate when things move), on eight apps from Windows Settings to Resolve Free
- **Then:** S6 (chat and vision running together), S8 (recovering from interruptions) and S9 (teaching by keyboard)
- Compare small and larger vision models, OCR and computer vision for accuracy, delay, GPU memory and CPU use
- **Part B, app foundations:** S1 (overlay) and S2 (wake word)
- Part A can use small throwaway Python scripts, since Python is installed. Rust and Microsoft C++ Build Tools are needed only for part B. I'll ask before every install, model download and first screen capture.
- **Done when:** a results table shows, for each app, accuracy **and** coverage, which methods work, where they fail and what the fallback is; and the plan is updated to match. See the [test plan](UNIVERSAL_VISUAL_INTELLIGENCE.md#tests).
- **You'll learn:** the terminal, Git, what a program is made of.

### Phase 2: Desktop foundation
- App shell, orb, main window, tray icon, design system
- Settings, permission broker, emergency stop, activity log
- **Done when:** it starts in under 2 seconds, idles below 2% CPU, respects reduced motion, and the emergency stop works.
- **You'll learn:** TypeScript basics, React components, styling.

### Phase 3: Local AI brain
- Ollama connection, streaming chat, local memory storage and saved history
- Model centre, router, benchmark on your laptop
- **Done when:** chat works offline, you can switch models, and the daily model is chosen from test results.
- **You'll learn:** how apps talk to each other, databases, what a model is.

### Phase 4: Voice
- Hold-to-talk first, then speech, then "Hey Jack", then interruption, then dictation
- **Done when:** the voice targets in the [specification](JACK_PRODUCT_SPECIFICATION.md) are measured and met, or honestly revised.
- **You'll learn:** audio, state machines.

### Phase 5: Universal screen intelligence
- Window and region capture, preview, app block list
- Layers A, B and C feeding one screen map with regions and relationships; no app-specific code
- Separate grounding process; the chat model can't supply coordinates
- Temporary task memory and before-and-after comparison; documented limits for administrator, protected and fullscreen windows
- Experiment S6 again beside After Effects, then creative mode
- **Done when:** the Phase 1.5 tests are repeated on the real app; it also passes on **two unseen apps you choose at the end**; and no image is found on disk afterwards.
- **You'll learn:** images, coordinates, privacy testing.

### Phase 6: Universal overlay and guidance
- All overlay marks, confidence levels, tracking, instant hide, pause, step engine, keyboard teaching, recovery from failed steps and interruptions
- No Photoshop or other app connection in this phase
- **Done when:** the cinematic title walkthrough in Resolve Free and the mask walkthrough in Photoshop each work 9 times out of 10 using screen understanding alone; a guided task works in **two more unseen apps**; and the accuracy goals in the [test plan](UNIVERSAL_VISUAL_INTELLIGENCE.md#tests) are met or honestly revised.

### Phase 7: Learning Studio
- Lesson format, player, hints, exercises, review, progress
- Connected to universal screen intelligence, so it can teach any visible app, with or without a prepared course
- For unfamiliar apps: finds official documentation, explains the terms and drafts a walkthrough checked against the screen. Works offline with manuals you provide.
- First full course: After Effects beginner module with a real project
- **Done when:** you have finished that module using only Jack, and completed one useful task in an app that has no prepared lesson.

### Phase 8: Memory
- Suggested memories, memory centre, search by meaning, projects, export and delete
- **Done when:** deleted items are truly gone and never reappear in answers.

### Phase 9: Research
- Swappable search, page and PDF reading, citations, hidden-instruction tests
- **Done when:** every citation opens a real page that supports the claim, on a 20-question test.

### Phase 10: Agents
- Planner, file tools, app tools, approvals, history, schedules
- Order: read-only, then files in one folder, then controlling apps
- **Done when:** a set of trick pages and files cannot cause an unapproved action.

### Phase 11: Optional app integrations
- Extra accuracy and automation on top of universal guidance
- Order: Photoshop, After Effects, Premiere, Blender, Resolve, Figma
- **Done when:** each app has a tested skill and a list of what it can't do, and basic teaching still works with every integration switched off.

### Phase 12: Plugins
- Plugin format, permissions, MCP connections, extra model and voice providers
- **Done when:** a sample plugin works and is blocked from doing anything it didn't declare.

### Phase 13: Release
- Full test pass, performance, security review, installer, user guide
- An unsigned installer triggers a Windows warning. Signing certificates usually cost money and aren't needed for personal use.

## Status tracker

| Phase | Status |
|---|---|
| 1 | Complete; technical direction approved 22 December 2026 |
| 1.5 | In progress. See [results](EXPERIMENT_RESULTS.md). |
| 2 to 6 | Started together at your request, before Phase 1.5 finished: app, local and online AI, voice, screen reading, and the teaching pointer. None has met its full "Done when" list yet. |
| All others | Designed only |
