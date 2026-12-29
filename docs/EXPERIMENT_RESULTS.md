# Experiment results

Real measurements from Phase 1.5. Nothing goes in this file unless it was run on your laptop. The method is in the [test plan](UNIVERSAL_VISUAL_INTELLIGENCE.md#tests).

## Progress

| # | Experiment | Status |
|---|---|---|
| S3 | What can each layer read in eight apps? | **Started:** 2 of 8 apps captured and compared; text readers compared |
| S7 | Understanding panels and relationships | Not started |
| S4 | Locating controls: accuracy and coverage | **Started:** mock-up and practice app; first looks at real apps |
| S5 | Staying correct when things move | **Started:** following a moving window |
| S6 | Chat and vision running together | **Started:** one model does both; memory is released afterwards |
| S8 | Recovering from interruptions | Not started |
| S9 | Teaching by keyboard | Not started |
| S1 | Overlay | **Started:** works over a plain window |
| S2 | "Hey Jack" | **Started:** computer voices only |

## S3, layer A: what apps tell Windows

**22 December 2026. First look, counts only.** Tool: [s3_count_controls.ps1](../experiments/s3_count_controls.ps1). No screenshots, nothing installed, no names saved.

| App | Controls reported | Visible | Clickable and visible | Of those, with a name | Time |
|---|---|---|---|---|---|
| Windows Settings (Display page) | 134 | 106 | 39 | 39 | 0.2 to 0.3 s |
| File Explorer | 113 | 113 | 62 | 62 | 0.2 s |

Two runs gave the same counts.

**What this shows:** in these two apps, Windows can supply names quickly for the clickable controls it reports.

**What it doesn't show:**
- It isn't accuracy or coverage. A control Windows leaves out can't appear in this table. Finding those needs a comparison with what is visible on screen.
- Having a name doesn't mean the name is helpful, or that the position is right.
- These are the two easiest apps. They say nothing about Resolve or Blender.
- The tool measures the largest File Explorer window. One was already open, so the count may be from that window rather than the test one.

## S3, text reading on computer-drawn pictures

**22 December 2026.** Tools: [s3_ocr_synthetic.py](../experiments/s3_ocr_synthetic.py) and [s3_ocr_tuning.py](../experiments/s3_ocr_tuning.py). No screen capture. The program draws 44 menu-style labels on a 2560 × 1600 picture, so the right answers are known exactly. A label counts only if the text **and** its place are right.

"Size" is the font height setting in pixels. Ordinary Windows text at your 150% scaling is about 18.

**Labels read correctly out of 44.** Each cell shows dark theme / dim text on dark / light theme.

| Reader | Size 10 | Size 12 | Size 14 | Time | Processor work |
|---|---|---|---|---|---|
| Windows OCR | 4 / 2 / 3 | 42 / 39 / 41 | 42 / 37 / 43 | 0.11 s | 0.1 s |
| Windows OCR, picture doubled | 41 / 38 / 43 | 44 / 43 / 44 | 43 / 44 / 43 | 0.34 s | 0.6 s |
| Windows OCR, picture tripled | 42 / 39 / 44 | 44 / 44 / 44 | 44 / 43 / 44 | 0.79 s | 1.2 s |
| RapidOCR, 4 threads | 43 / 44 / 44 | 44 / 44 / 44 | 44 / 44 / 44 | 1.93 s | 10.7 s |
| RapidOCR, all cores | 43 / 44 / 44 | 44 / 44 / 44 | 44 / 44 / 44 | 3.24 s | 74.9 s |

At sizes 18 and 24, the two readers tested (plain Windows OCR and RapidOCR on all cores) read all 44. The all-cores times cover sizes 10 to 24; the others cover 10 to 14. "Processor work" adds up all cores.

RapidOCR on one panel (800 × 1000) took 0.40 s and read 71 of 72 labels.

**What this shows**
- Windows OCR nearly fails on the tiniest text, but simply doubling the picture fixes most of it.
- RapidOCR is the most accurate, and must be limited: using every core was both slower and far heavier.
- **Provisional design:** Windows OCR on a doubled picture for the whole window, then RapidOCR on one panel when a label matters or looks doubtful.
- Windows OCR ran in a plain Python program, despite Microsoft's note about "package identity". It still needs checking inside the real app.

**What it doesn't show:** real apps. Drawn labels are clean and evenly spaced, on a plain background, in one font. Expect lower scores in Photoshop or Resolve. This is one run, so small differences between readers mean little.

## S3, real windows: do the layers agree?

**22 December 2026.** Tool: [s3_window_layers.py](../experiments/s3_window_layers.py). One picture each of Settings (Display page) and a File Explorer window showing the Jack folder, with your permission. The pictures stayed in memory and only counts were printed.

Capture took 0.18 to 0.30 s. Size and position matched what Windows reported, and neither picture was black.

| | Settings | File Explorer |
|---|---|---|
| Text labels named by Windows | 49 | 23 |
| Read exactly: Windows OCR | 39 | 15 |
| Read exactly: Windows OCR, doubled | 37 | 15 |
| Read exactly: RapidOCR | 40 | 9 |
| Named clickable controls | 50 | 93 |
| ...with that name readable on them (Windows OCR) | 24 | 32 |
| ...with different text on them | 10 | 36 |
| ...with no text found, usually an icon | 16 | 25 |

**What this shows**
- **Real windows are much harder than drawn labels.** Exact matches fell from nearly all to between 39% and 82%.
- The doubling trick made no useful difference here, probably because this text is already large enough. It is for small text, not everything.
- About half or more of the clickable controls don't show the name Windows gives them. So layer A knows things sight can't, and in apps without layer A, Jack must recognise icons by appearance. This is why layers must be combined.

**Limits:** some mismatches may come from the scoring, not the reading. A label can be partly hidden, or its spoken name can differ from what is shown. I haven't checked them one by one.

## S1 and S5, first look at the overlay

Tool: [s1_overlay.py](../experiments/s1_overlay.py). A native Windows overlay above a plain test window, on one screen at 150% scaling. No capture.

| Check | Result |
|---|---|
| Mouse passes through to the window below | Yes |
| Takes the keyboard | No |
| Windows accepted the "hide from captures" setting | Yes; not yet confirmed with an actual capture |
| Delay when following a moving window | Usually 2.6 ms, at most 5.0 ms |
| Leftover position error | 0 pixels |
| Processor use while following | 5% of one core |

**Not tested yet:** fullscreen and administrator apps, several monitors, other scaling, scrolling, and the overlay inside Jack itself.

## S4, finding controls by sight

**On a drawn mock-up** ([s4_grounding_mock.py](../experiments/s4_grounding_mock.py)), `qwen3.5:9b` alone found 20 of 20 controls and refused 8 of 8 trick questions, in about 1.3 s each.

**In a practice app it did much worse.** Its guesses were up to 440 pixels off. Windows' text reader, on the same picture, had every label in the right place. So the design changed:

- Jack reads every label on screen and numbers them. The AI must **pick a number**, so it can't invent a button.
- The position always comes from Windows or the text reader, never from the AI.
- The AI's own eyesight is used only for icons without words, and then only an area is shown.

## A whole lesson

Tool: [lesson.mjs](../tests/lesson.mjs). A pretend editor that reports **no controls** to Windows, and a pretend student who clicks exactly where the pointer rests. Goal: "Add a cinematic title to my timeline".

| Version | Reached the goal | Steps | Pointer on the thing it named |
|---|---|---|---|
| First design | No | gave up | 0 of 1 |
| Numbered labels | Yes | 5, one detour | 5 of 5 |
| Shorter answers | Yes | 7, two wasted clicks and one refusal | 6 of 6 |
| Remembers its plan, ignores window buttons | Yes | 4, no detours | 4 of 4 |

Each step takes about 4 to 6 s. The first takes 7 to 12 s while the model loads.

**Real apps, first step only, nothing clicked:** for "Add a sphere" in Blender it chose the **Add** menu. For "Turn on dark mode" in Windows Settings it chose **Personalization**, but drew nothing because another window was covering it. That behaviour has since been changed and not retested.

**What this doesn't show:** a full lesson in a real app, or accuracy and coverage across the eight planned apps. The practice app has large, clear labels and one goal.

## A whole lesson in DaVinci Resolve Free

**22 December 2026.** Resolve 21.0.3 with an empty project, using no scripting or plugin. Goal: "Add a cinematic title to my timeline". Real mouse clicks, made only where Jack pointed. Tool: [live.mjs](../tests/live.mjs).

In the final version it took 2 steps and about 29 seconds, including thinking time:

1. **Click "Titles"**, confirmed by Windows, which reports Resolve's main buttons.
2. **Drag "Candy" to the timeline**, found by reading the screen, with the landing area shown on the timeline.

Then Jack asked "Is that what you wanted?". The title was on the timeline.

**It took several tries to get there.** Each problem is now fixed:

| Problem found | Fix |
|---|---|
| Missed quick clicks and drags | Uses Windows' own mouse notifications, only during a lesson |
| Could only teach clicks | Shows drags, with a rough landing area |
| **False positive:** pointed at the Timeline *menu* because "timeline" was in the sentence | Names must match exactly, and pointer and words always name the same thing |
| Said it was finished when only a panel was open, and also missed real finishes | The AI no longer decides. Jack asks you after a drag, or when it would repeat a step. |

**What this doesn't show:** one goal, in one app, on one page of Resolve. Harder goals, Resolve's other pages and other creative apps are untested. "Cinematic" was not judged: it picked titles near the top of the list.

## S2 and speech

Kokoro's voices played the person. No microphone was used for these.

| Test | Result |
|---|---|
| "Hey Jack" noticed | 10 of 11 voices |
| False alarms on 8 similar sentences, 3 voices each | 3 of 24, all on "hijack" |
| Sentences understood word for word | 4 of 4, about 0.1 s each |
| "Hey Jack" to finished words, in real time | Works |

A real room, a real microphone and your own voice still need testing, and so does the 8-hour false alarm goal.

## Graphics card

Graphics memory in use was 0 MB before a lesson and 0 MB three seconds after it ended. Speech runs on the processor only.

## Test setup

| Item | Value |
|---|---|
| Active screens | One, 2560 × 1600 at 150% scaling |
| Test packages | 347 MB in `experiments/.venv`; versions in [requirements.txt](../experiments/requirements.txt) |
| Screen captures taken | Settings, File Explorer, the practice app and an empty Blender scene. None saved. |
| Still needed for the monitor tests | A second screen, or the virtual display driver, with different scaling. You'll be asked before any display setting changes. |

## Accuracy and coverage

Empty until S4 runs. Both numbers will always appear together.

| App | Accuracy | Coverage | False positives | Wrong position | Missed | Trick questions refused |
|---|---|---|---|---|---|---|
| *No results yet* | | | | | | |

## Speed, load and listening, 22 December 2026

Measured in the test build with `qwen3.5:9b` on this laptop.

| What | Before | After |
|---|---|---|
| Thinking time per lesson step | about 3.9 s | 2.2 s |
| First step, model not loaded | 9 to 10 s | 6.4 s. About 2.5 s less is expected when the model loads while you talk; that saving was not measured |
| Lesson clicks that were right | 4 of 4 | 4 of 4 |

While thinking: 6.1 GB of graphics memory, about 1.4 GB of system memory in Ollama, and short peaks of about 180 W. Afterwards: 0 GB on the graphics card.

"Hey Jack" with computer voices: 9 or 10 of 11 heard, varying between runs. "Hijack" and "jacket" no longer set it off; "Hey Jake" still can. Speech at 3% volume was still understood word for word.

Free web search: worked at first (2.6 s), then DuckDuckGo refused after repeated tests. Jack then declines questions about recent facts instead of guessing.

## Without Ollama, 23 December 2026

Jack's AI now runs in llama.cpp (build b13655, Vulkan), with the same model file.

| What | With Ollama | Built in |
|---|---|---|
| Short answer, AI already loaded | about 5 s | 1.0 to 1.4 s |
| 40 questions in a row | not tried | 40 answered |
| Loading the AI | 3 s | 6 to 7 s |
| Lesson clicks that were right | 4 of 4 | 4 of 4, twice in a row after the fixes below |

Two thinking faults were found on the way. A library sorted the answer's parts, so the model chose before it reasoned. And "New words: nothing" made it think a click had failed. Replayed 36 times with some randomness: 33 right, 3 declined, none wrong.

If the engine is ended on purpose, Jack starts it again and answers within 9 s. One unexplained hang was seen while two copies of Jack overlapped in testing.

The Windows installer (28 MB) was installed and removed in a test folder. Not tested: a full first download, the Light AI, another PC, or a computer without a graphics card.

## Linux, Mac, Light AI, voice and name, 23 December 2026

**Linux** (Ubuntu 24.04 in a separate WSL system called JackTest, on an X11 desktop held in memory, no graphics card): the installer installs and opens. A whole lesson reached its goal with every click on the right button, about 25 s a step on the processor. Not tried: a real Linux PC, sound, the microphone, a graphics card, or Wayland.

**Mac:** the Mac parts match Apple's own definitions (type-checked), but have never been built whole or run.

**Light AI** (Qwen 3.5 4B): two lessons, 4 of 4 clicks each, with 3.9 GB of graphics memory in use.

**Voice:** all 6 feelings and 8 effects, and one mix of two voices: the speech reader missed no word. Nobody has judged by ear how they sound.

**Name:** Nova, Friday and Luna 5 of 5, Aurora 4 of 5. Zephyr 0 of 5 before Jack learned to listen to a name's sound first; not measured since.

**"Hey Jack":** 28 computer voices, two sentences each. The detector alone hears 53 of 56, but the careful reader wrote the name in unexpected ways ("Hey Jax", "Хей, Джак"). Accepting those raised what gets through to 49 of 56.

**Full AI as other people get it** (Qwen 3.5 9B from Hugging Face): both fingerprints match, one lesson with 4 of 4 clicks right, and all six questions passed.

**Answers cut off, not reproduced:** in two runs of the six-question test, one with this download and one with the usual AI, every answer was cut off. For a question without an app, the code allows only one cause: a stop request (the stop key, the tray menu, Esc, the X, Jack's icon or the Stop button). The log didn't say which, so who or what sent them is unknown. The next four runs passed. Jack's activity log now names where each stop came from.

## Smarter and faster lessons, 24 December 2026

**Why Jack was slow and wrong.** It planned from scratch at every click (about 5 s each), knew nothing about any app's layout, took Wikipedia articles as instructions when the web search refused it, and was penalised for repeating words, although button names must be repeated exactly.

**What changed.** Short guides to nine apps. One quick question without a picture decides which known task is meant. After that, Jack's own code follows the way step by step, and the AI only looks when something doesn't match.

| Real Blender 5.0, whole lessons, Blender itself checks the result | Before | Now |
|---|---|---|
| First step, 8 tasks | about 3 of 8 useful | |
| 15 tasks and one course lesson | | 16 of 16 in the last runs |
| Wait per step | about 5 s | 0.7 s typical |
| First step while the AI is loading | 10 to 17 s | 7 to 9.5 s |

The clicks are simulated inside Blender, exactly where Jack points. The goals were chosen by me and the guide was improved on some of them, so expect less on new goals.

**Knowing the task** (experiments/s9_known_task.py, 48 phrasings): asking only "which task is it" was right 32 times, and once chose Delete for "select everything". Saying what the task does before judging it: 42 times.

**Without a guide** (practice app): 4 of 4 clicks right, about 2.5 s of thinking for a new step.

**The stall.** Now and then an answer took over 20 s. The engine's log showed why: it froze on the calculation right after copying a checkpoint of its memory from the graphics card. Jack doesn't need checkpoints, so they are switched off. Four of the five long runs before that stalled, none of the four after.

**Mac:** the first build on a real Mac (GitHub's) failed because of a missing build switch, now added.

Later that night the Mac version built, passed the same 64 checks, installed from its `.dmg` and opened on GitHub's Mac, and its AI engine started. Seeing the screen, pointing, hearing and speaking are still untried there.

## Whole projects, watching, and rethinking, 28 December 2026

**The report:** "Help me make an EC11 encoder knob" in Onshape stopped after the first sketch, and Jack kept asking to click Done.

**Planning** (experiments/s10_project_plan.py). Left to itself, the AI says an EC11 shaft is 3 mm and adds pointless screw holes. Given the app's guide with real sizes, it plans a proper knob in 3 seconds. Up to 700 tokens of thinking took 11 seconds and wasn't better. Its LED circuit was a short circuit, so common projects now have plans written and checked by hand: two for Onshape, one for KiCad, one for Blender.

**Watching.** Once the person is still, the AI compares a picture from before the step with one from now, names the difference, and only then judges. In Blender it told a scale of 0.000, while the number was still being typed, from the finished 0.050. A table was built and joined in 35 to 47 steps, 8 to 12 of which were noticed without a click on anything Jack pointed at. The last step, choosing a colour, is one the test can't perform.

**Rethinking.** Asked for a new idea, the AI repeats the old one in other words. So it now gives six at once, Jack's code drops any with the same key words as a failed one, and checks again what the idea comes down to on this screen. Five different ideas in a row in 5 of 6 tries; in the sixth it said it had run out.

**Which task is it?** (experiments/s9_known_task.py) With projects at the top of the list, nearly everything became the knob. At the end of the list: 54 of 59 right. Asking for the size of the wish in the same question made it doubt itself (47 of 59), so that is a second question, asked only if none fits.

**The freezes** were the graphics card, not the checkpoints blamed on 24 December. Windows logged nvlddmkm 153 around each, and someone with the same chip, processor and kind of model reports the same (llama.cpp issue 27330). Since "graph replay" is off, at no cost in speed: no such event in more than an hour of tests. Without it, a script froze again.

**A wrong pointer** was found and fixed: in Blender, a misread menu item lost against a box elsewhere with the same words. What has just appeared now always comes first.

**In a real Onshape** (signed in, in Firefox): its title says "Part Studio" and never "Onshape", so Jack reads the site's address from the browser. Firefox's own menus are left out, and the toolbar's icons have no names at all, so the guide uses Onshape's documented shortcuts. The knob gets its 7-part plan, in 6.5 s with loading and 2.6 s without, and the pointer sits exactly on "Top". Nothing was clicked there, so the later steps are untried.

**Long talk.** A minute of speech with ten pauses arrives complete. Before, Jack measured silence on the clock, which ran on while it was busy reading, and it stopped after 45 seconds and refused more than 500 letters.

## Listening before making

"Jack isn't fully listening and is jumping straight into making." Three causes: a checked plan was followed with its own sizes whatever they said, step 1 came right after the plan, and a turn ended by time alone, even after "with a".

**Every detail** ([s11_every_detail.py](../experiments/s11_every_detail.py)): asked to fit the plan to a wish in one go, the AI got 2 of 7 right. When it first lists what was said and then decides thing by thing, 10 of 11. It may only swap numbers, leave parts out and add parts, so the checked clicks stay as they are. The code refuses numbers nobody said, looks again if a size is missing, and knows the standard holes for screws.

**A whole try** ([listening.mjs](../tests/listening.mjs)): a rambling wish of five sentences keeps its 22 mm, 18 mm and the dent on top. Then "don't round the top edge, and make it 25 wide" changes just that, in 2 s. The first plan takes about 18 s with loading. Nothing starts before "start". The later steps of parts the AI adds itself, such as the dent, are untried.

**Pauses.** After "and" or "with a" Jack waits 6 s, in a description at least 3.5 s, and after "next" still 1.9 s.

## Endless talk, failures and detail

**Freezing while someone talked.** Jack wrote down each stretch of speech on the same thread that listens, so its ears stopped meanwhile. That now happens on a thread of its own. Three minutes without one pause arrive complete (36 of 36 things), and listening never waits more than 4 ms. A ramble of 2,100 letters keeps every size and extra: it is taken in piece by piece, in one go the answer grew too long and was lost. While Jack thinks or shows a plan, people can go on talking without "Hey Jack". Tried with made voices, not with a real microphone.

**After a failure** ([recover.mjs](../tests/recover.mjs)): Jack compares the screen from before and after, says what was left behind and how to clear it, usually with Ctrl+Z, then gets several ideas and weighs them in a second question. Tried with two mistakes made on purpose in Blender, and one "I can't find that".

**Detail.** How exactly to do a step comes about 1.2 s after the step itself, so it holds nothing up. It is written by the small model from the picture, and may be wrong about where something is.

**Pace.** Half done no longer counts as done at the second look; Jack says what is still missing. "Too fast" shows the step before again.
