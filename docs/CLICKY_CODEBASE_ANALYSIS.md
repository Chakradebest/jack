# Clicky codebase analysis

Repository: [github.com/farzaa/clicky](https://github.com/farzaa/clicky), commit `e71105c` (28 October 2026). That commit only changed the README; the last code change was in April 2026. This is **not** the current HeyClicky product, whose newer code is private.

I read the README, the architecture notes, the main control file, the pointing logic, the analytics file and the server file. I skimmed or skipped the interface files. I did not run it, since it needs a Mac.

## What it is

About 7,900 lines: a Mac menu-bar app in Swift and one small cloud server file in TypeScript.

```
Hold Control+Option
  -> microphone audio is streamed to AssemblyAI (cloud) and becomes text
  -> screenshots of all screens + the text go to Claude (cloud)
  -> the reply comes back, possibly ending in [POINT:x,y:label:screenN]
  -> ElevenLabs (cloud) speaks it
  -> a blue triangle flies to x,y
```

| Part | How Clicky does it | Reusable for Jack? |
|---|---|---|
| App shell | Swift / SwiftUI, Mac only | No |
| Screen capture | Apple ScreenCaptureKit | No |
| Hotkey | Apple event tap | No |
| Speech to text | AssemblyAI, with OpenAI or Apple as fallbacks | No, paid or Mac-only. The *idea* of swappable providers is good. |
| AI | Claude through a proxy server | No, a paid API |
| Speech | ElevenLabs | No, a paid API |
| Pointing | Position tag at the end of the reply | Idea only |
| Memory | Last 10 exchanges, lost on exit | No |
| Agents, wake word, offline mode, lessons | Not in this code | Nothing to reuse |

## What I noticed

- **Pointing is unverified.** The app reads the coordinates, keeps them inside the screen, and converts them to the right monitor. It never checks that a control exists there.
- **An unused detector.** `ElementLocationDetector.swift` is a separate way of finding elements, but I found nothing in the app that uses it.
- **Conversations go to analytics.** `ClickyAnalytics.swift` sends the full text of what the user said and what the AI answered to PostHog. This is the old open-source version; I can't say what today's app does. Jack will have no analytics.
- **Good design ideas.** Secrets are kept out of the app, windows don't steal keyboard focus, and speech providers can be swapped.

## Decision

**Copy no code.** It is written for a different operating system and depends on three paid services. The licence would allow reuse, but there is little to gain.

General ideas worth building independently: a press-to-talk state machine, focus-safe overlay windows, converting between screenshot and monitor coordinates, and swappable speech engines.
