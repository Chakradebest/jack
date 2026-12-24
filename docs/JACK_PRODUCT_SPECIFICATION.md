# Jack product specification

What Jack should do, written so each item can be tested. Targets marked † are goals I chose, not measured results.

## 1. Activation and voice

| Requirement | Target |
|---|---|
| "Hey Jack" works offline | At least 9 of 10 tries at normal speaking distance † |
| Few false alarms | Fewer than 1 per 8 hours of normal use † |
| Hold-to-talk | Always works, even with the wake word off |
| Time from finishing your sentence to Jack's first sound | Under 2 seconds with the model loaded † |
| Interrupting | Speech stops within 0.3 seconds † |
| Mute | One click or one key; survives a restart |
| Settings | Microphone, speaker, voice, speed, sensitivity |

**States.** Idle → Listening → Thinking → Speaking → Idle, plus Muted and Error. Each has its own shape and text label.

Before the wake phrase, audio stays in a memory buffer of a few seconds that is constantly overwritten. It is never saved.

## 2. Screens

| # | Screen | Purpose | Phase |
|---|---|---|---|
| 1 | Orb | Small when idle, expands when active | 2 |
| 2 | Conversation | Chat with history and search | 2 to 3 |
| 3 | Voice | Live state, captions | 4 |
| 4 | Learning Studio | Courses, lessons, progress | 7 |
| 5 | Screen Intelligence | Pick a window or region, preview what Jack sees | 5 |
| 6 | Agent activity | Plans, approvals, history, stop | 10 |
| 7 | Model centre | Install, choose, remove, monitor | 3 |
| 8 | Research | Questions, sources, notes | 9 |
| 9 | Memory | View, edit, search, export, delete | 8 |
| 10 | Plugins | Skills and connections | 12 |
| 11 | Settings | Everything adjustable | 2 onward |
| 12 | Privacy dashboard | Live status, permissions, log | 2 onward |

Screens for later phases stay hidden until they work. No empty "coming soon" pages.

## 3. Visual design

- Near-black charcoal surfaces with thin light borders. Soft violet, blue and cyan used only for *active* things, so colour carries meaning.
- Windows Mica for the main window, Acrylic for small panels, solid colour if either is unavailable or battery saver is on.
- Text contrast of at least 4.5 to 1.
- Animations of 150 to 250 ms. With Windows' reduced-motion setting on, they become simple fades.
- Idle orb: still, with no constant animation, because that wastes power.

## 4. Screen intelligence

- Works on any app that is visible and can be captured, with no integration. See [Universal visual intelligence](UNIVERSAL_VISUAL_INTELLIGENCE.md).
- Jack never answers "that app isn't supported". It gives the best help it can and says what limits it.
- Capture happens only when you ask, or while a guided lesson you started is running.
- Choices: active window, chosen window, dragged region.
- Images stay in memory and are discarded after the answer. "Save this" is a separate, deliberate action.
- Block list: Jack never captures apps you list, such as a password manager or banking window.
- Understands regions and relationships, not just buttons and text.
- Keeps temporary task context (goal, step, controls found, what changed) and clears it when the task ends.

## 5. Visual guidance

Marks come only from the grounding process. The chat model can't choose coordinates.

Every highlight has a confidence level:

| Level | Meaning | What you see |
|---|---|---|
| Confirmed | Windows reports the control, and it is visibly there | Solid outline |
| Likely | Found by sight, and a second, independent check agreed | Dashed outline, "I think it's here" |
| Area only | The right region is clear, the exact control isn't | Soft region highlight, plus what to look for |
| Unsure | Checks disagree or nothing was found | No mark. Jack offers a keyboard route or explains in words, and asks for a closer look or for you to confirm. |

Marks available: outline, circle, arrow, label, numbered step, region, message. One key hides them all. The target is rechecked just before a mark is drawn.

**Mask example.** "Show me how to create a mask in Photoshop" → asks for screen permission → looks at the current screen → explains step 1 → highlights → waits → checks the result → continues. If you do something different, Jack explains rather than repeating itself. The same loop works in any app, with no plugin or scripting.

## 6. Learning Studio

- **Start:** what you want to learn, your level, your goal, your available time.
- **Roadmap:** beginner, intermediate and advanced modules, each ending in a real project.
- **Lesson loop:** one idea → demonstration → you try → Jack reviews → fix → continue.
- **Hints in three steps:** a nudge, then where to look, then the full answer.
- **Review in two parts:** things a program can check (does the layer have a mask? does the code run?) and opinions from the AI (is the timing pleasing?). Opinions are labelled as opinions.
- **Progress:** skills practised, repeated mistakes, spaced review.

**First flagship course:** After Effects, from the interface to an original 10-second motion-graphics piece. Lesson content is written and checked in advance. Jack personalises it, because small models invent menu names if left to improvise.

## 7. Agents

- Jack shows the plan before starting.
- Each action is labelled *read*, *change* or *consequential*. The last kind always asks.
- Stop with the panel button, by voice, or with the emergency key.
- A history records what was done, when, and who approved it.

## 8. Memory

- Jack suggests ("Should I remember that you prefer shortcuts?") and you decide.
- Types: preferences, projects, learning, apps, notes.
- Passwords, card numbers, health and ID details are never stored automatically.
- Everything can be edited, exported and deleted.

## 9. Resource targets

| Situation | Target † |
|---|---|
| Idle with wake word on | Under 2% CPU, no GPU model loaded unless you allow it |
| App without AI models | Under 300 MB RAM |
| Window ready after launch | Under 2 seconds |

## 10. Not planned

Phone apps, multi-user accounts, billing, cloning real voices, and financial actions.
