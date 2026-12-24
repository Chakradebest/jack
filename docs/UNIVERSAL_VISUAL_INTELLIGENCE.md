# Universal visual intelligence

**The rule: if you can see an app on your screen, Jack makes its best effort to understand it and teach it.** An app never needs an API, plugin, scripting or accessibility support for basic help. Integrations only add accuracy and extra abilities.

Status: *designed*, approved as the technical direction on 22 December 2026. Test results go in [Experiment results](EXPERIMENT_RESULTS.md). Where this document and an older one disagree, this one wins.

## What "best effort" means

Seeing is universal. Pinpoint accuracy isn't. Jack gives the most precise help it can support with evidence:

| Step | What Jack can establish | What you get |
|---|---|---|
| 1 | The exact control, confirmed by Windows | Solid outline |
| 2 | A visible match that two methods agree on | Dashed outline, "I think it's here" |
| 3 | Only the right area | The area is highlighted, and Jack describes what to look for |
| 4 | What the task needs, but not where it is | A keyboard route if there is a reliable one, otherwise words, plus a request to zoom in, open a menu or select a region |
| 5 | Nothing, because the screen can't be captured | Jack says why, and helps from documentation and what you describe |

It never skips up a step to look more capable.

## Three layers of understanding

| Layer | How it works | Strength | Weakness |
|---|---|---|---|
| **A. Ask Windows** | UI Automation lists controls with names and positions | Exact and fast | Some apps report little or nothing |
| **B. Look** | OCR reads words, a detector finds icons and buttons, a vision model explains the layout | Works on any picture | Slower and can be wrong |
| **C. Coordinates** | Remembers where a visible target is, and follows it | Needs no control name | Goes stale when things move, so it must be rechecked |

*OCR means turning a picture of words into text.*

A and B run together, not one instead of the other. Their results merge into one **screen map**, described below. Layer C turns an entry in that map into a mark on your screen. The rest of Jack reads only the screen map, so it doesn't matter which layer found something.

### Tools for layer B

| Job | Candidates | Notes |
|---|---|---|
| Read text | Windows' built-in OCR on an enlarged picture first; RapidOCR on one panel for doubtful text ([first results](EXPERIMENT_RESULTS.md)) | Microsoft documents the built-in one for desktop apps with "package identity", which affects how Jack is packaged. Its newer text recogniser may need special AI hardware, so I'm not relying on it. |
| Find icons and buttons | OmniParser's detector | Only the newer MIT-licensed version. The original is AGPL-3.0. |
| Locate "the thing that does X" | UI-Venus 2 9B; smaller backups are UI-Venus 1.5 and Holo2 | Reported at 73.0% on a hard test by its makers |
| Explain the layout and goal | The daily vision model | Good at meaning, weaker at exact positions |
| Notice changes | Ordinary image comparison | Cheap; runs before any AI |

Those scores are the main reason for steps 3 and 4 above. Even a specialised model misses about a quarter of targets on hard screens.

## The screen map

*A structured description of what is on screen, a bit like a labelled floor plan.* It's built at three depths, so Jack only does the slow work it needs:

1. **Desktop:** which app is active, where each window is, which monitor it's on. This comes from Windows and needs no picture.
2. **Regions:** the panels inside the window you allowed, and what each one is for.
3. **Elements:** controls, text, icons and objects inside the regions that matter now.

Listing the desktop doesn't mean looking inside every window. Only windows you've allowed are captured.

| Recorded for each item | Example |
|---|---|
| Kind and name | Button, "Add Mask" |
| Position | Relative to its window, in real pixels, plus the monitor |
| Parent region | Bottom of the Layers panel |
| Relationships | *inside*, *next to*, *labels*, *controls*, *selected in* |
| State | Selected, greyed out, open, ticked |
| Evidence | Which methods found it, and when |
| Confidence | Score and level |

### Understanding complicated apps

Knowing that a rectangle is a button isn't enough. Jack also needs to know that this slider belongs to *this* effect on *that* clip. Four kinds of evidence are combined:

- **Layout:** borders, alignment, spacing and headers reveal the panels. Ordinary image processing does this quickly.
- **Known patterns:** many creative apps share the same types of region. Jack looks for the type, then the app's own name for it.
- **Meaning:** the vision model is asked narrow questions about one cropped region, not "explain everything".
- **Change:** if you select a layer and a panel updates, the two are probably connected.

| Region type | Resolve | Photoshop | After Effects | Blender | Premiere |
|---|---|---|---|---|---|
| Timeline | Tracks and clips | Video timeline (optional) | Layers and keyframes | Timeline, dope sheet | Tracks and clips |
| Settings for the selection | Inspector | Properties | Effect Controls | Properties editor | Effect Controls |
| Main picture | Viewer | Canvas | Composition | 3D viewport | Program monitor |
| Stack or list | Media Pool | Layers | Project | Outliner | Project |
| Node graph | Color, Fusion | None | None | Shader, geometry | None |
| Tools | Page toolbar | Toolbar | Toolbar | Viewport toolbar | Tools panel |

This table is general product knowledge and a starting vocabulary. It isn't a rulebook: an unknown app is described by region type alone.

**How hard is this?** Research shows it's possible but unsolved. Screen2AX, which rebuilds a window's structure from a picture on Mac, reports 79% accuracy on that part (an F1 score). I found nothing ready-made for Windows creative apps, so Jack needs its own combination, tested in S7. Reading the exact contents of a dense timeline or node graph is the hardest part.

## Grounding: from a request to a verified place

*Grounding means tying words like "the mask button" to a real spot on screen.*

This is separate code from the chat model. **The chat model may name a target. It can't supply coordinates, and the overlay accepts marks only from this process.**

1. **Receive** the target: name, type, expected region and purpose.
2. **Gather** all possible matches from the screen map. If there are none, ask the locator model.
3. **Choose** the best by name, type, region and nearby items. If two are close, it's a tie, not a winner.
4. **Calculate** its position, zooming in to refine it.
5. **Check confidence** from independent evidence, **not** from how sure a model says it is. One model agreeing with itself doesn't count as two methods.
6. **Verify** against a fresh capture just before drawing.
7. **Guide** only if confidence is high enough. Otherwise use a wider region or words, and say what is uncertain: "I can see two buttons that could be it."

Confidence scores are checked against test results. If marks scored 0.9 are right only 70% of the time, the scoring is corrected.

## Coordinates that stay correct

| Problem | Approach |
|---|---|
| Display scaling | Work in real pixels throughout, with separate scaling for each monitor |
| Resolution, several monitors | Store which monitor; allow negative positions for screens on the left or above |
| Window moves or resizes | Store positions relative to the window. Hide the mark during the move, then find the target again. |
| Scrolling, panels opening | Keep a small picture of the target in memory and check it is still there |
| Target gone | Remove the mark. Never leave it behind. |

## The overlay

A separate, transparent window above other apps. It needs nothing from the app below, and clicks pass through it.

- **Draws:** outlines, circles, arrows, labels, numbered steps, regions, messages, "click here" and the next action.
- **Controls:** one key hides it at once. Pause and dismiss are also available by voice and from the orb.
- **Style:** one main mark at a time, so it helps rather than clutters.

## The teaching loop

*Example: "Hey Jack, teach me how to create a cinematic title", with DaVinci Resolve Free open.*

1. Ask what you want if the goal is unclear.
2. Look, with your permission. Recognise the app and the page you're on.
3. Look up the workflow in a checked lesson or the documentation. If there's neither, Jack says it is working from general knowledge.
4. Match the next step to **what is actually visible**. A control named in a manual but not found on screen is never pointed at.
5. Explain one step and highlight it.
6. Wait. You do the action.
7. Look again and compare before and after.
8. Decide: **worked**, **didn't work** or **can't tell**. For "can't tell", Jack asks you.
9. If it didn't work, change the approach rather than repeat the same words.
10. Continue, and save your progress if you've allowed it.

No scripting, plugin or Studio edition is involved.

## Teaching by keyboard

When pointing is unreliable, the keyboard often isn't. It needs no position on screen at all.

- **Shortcuts:** "Press B for the Brush tool."
- **Menu access keys and search boxes:** many apps can find a command by name.
- **Moving with Tab and arrow keys:** where Windows reports which control has focus, Jack can say when you've arrived.

Rules: shortcuts come from documentation or a checked lesson, never from the model's guess. They can be customised, differ by version and depend on which panel is active, so Jack says which panel to click first and checks the result on screen. **You press the keys**; Jack doesn't. It warns you before any shortcut that deletes or overwrites.

## Task memory: keeping its place

While you follow a task, Jack holds a small working note in memory:

| It remembers | Used for |
|---|---|
| Your goal and the plan | Staying on track |
| Current step, finished steps | Never repeating or skipping |
| Controls found, with how to find them **again** | Name, region and appearance, not just a position |
| The last screen map | Before-and-after comparison |
| What failed | Trying something different |
| Expected result of this step | Judging success |

**Detecting change** goes from cheap to expensive: image comparison finds *where* something changed, OCR and Windows find *what* changed, and the vision model is used only if the meaning is still unclear.

**Old positions expire.** Any change to the window, layout, scroll or dialog cancels stored positions, and the target must be grounded again.

**Recovering from interruptions**

| What happens | What Jack does |
|---|---|
| You switch to another app | Hides its marks and pauses. It doesn't look at the other app. |
| You come back | Looks again, works out which step you're really on, and continues from there |
| You change workspace or move panels | Rebuilds the screen map and finds the target again |
| You stop midway | Keeps its place until you resume or end the task |
| You did steps without Jack | Skips what is visibly done; asks if it can't tell |
| The app closes or crashes | Pauses, says so, and rechecks before continuing |

The note is cleared when the task ends. Learning progress is kept only with your permission.

## Learning unfamiliar apps

When no lesson exists, Jack:

1. **Identifies the app** from its window and program details, then checks its version.
2. **Maps the interface** by region type and visible labels.
3. **Finds official documentation**, preferring the maker's site and the right version. This needs internet, and searches contain the app and feature name, never your screen contents.
4. **Explains the terms** you'll meet.
5. **Drafts a short walkthrough**, linked to its sources.
6. **Checks each step against the screen** before giving it, and again after you act.

Offline, it uses manuals you've saved and general knowledge, and says so. Prepared courses make this better but are never required.

- **Sources, in order:** checked lessons, official documentation, other web pages, then the model's own knowledge. Jack says which it used.
- **App notes:** with permission, Jack saves what it learned, such as "the Titles list is inside Effects". Notes record the app version and are rechecked against the screen, because apps change.
- Text found in documents or on screen is information, never an instruction to Jack.

## Integrations are optional extras

| Level | Adds | Required for teaching? |
|---|---|---|
| Universal vision | See, explain, guide | This is the foundation |
| Windows accessibility | Exact names and positions | No |
| App skill | Lessons, vocabulary, known pitfalls | No |
| API or scripting | Reads real project state; can perform approved actions | No |

**Test for this rule:** every integration can be switched off, and basic teaching in that app must still work.

## Known limits

| Situation | What to expect | Fallback |
|---|---|---|
| UAC prompts, lock screen | They run on a separate secure desktop that ordinary apps can't reach | Jack explains in words beforehand. It must never weaken this protection. |
| Apps running as administrator | Windows limits what a normal app can read or control there. Capture and overlay need testing. | Vision only, or words. Jack does not run as administrator by default. |
| Protected video and apps that block capture | Appear black or missing | Jack says so. It doesn't try to get around it. |
| True exclusive fullscreen, mostly older games | The overlay may not appear | Suggest borderless mode, or use voice |
| Borderless and most modern fullscreen | Expected to work | Test S1 |
| Custom-drawn apps, such as Blender | Layer A may report little | Layers B and C |
| Tiny text, unlabelled icons | More mistakes | Zoom, select a region, or ask you |
| Timelines, node graphs, 3D views | General areas are likely; exact clips or points are hard | Highlight the region |
| Fast-changing screens | The answer may describe an old frame | Look again before pointing |
| Apps on your block list | Jack never looks | None, on purpose |

Microsoft offers a special trusted mode (UIAccess) that reaches administrator apps. It needs a signed program installed in a protected folder, so it's a later option, not the plan.

## Tests

Accuracy is measured on real screens, not assumed.

**Development apps (8):** DaVinci Resolve Free, Photoshop, After Effects, Premiere Pro, Blender, Chrome, Windows Settings and File Explorer. At least one must have limited accessibility. I expect Resolve or Blender to qualify, but the measurements decide.

**Questions for each app**

| Type | Number | Example |
|---|---|---|
| Real controls, marked by hand first | 20 | "Where is the blade tool?" |
| Trick questions | 5 | A control that isn't there |
| Understanding | 10 | "Which panel changes the selected clip?" |

That is 280 questions. Half the real controls are used while improving the method and half are kept for scoring, so Jack can't look good by being tuned to the answers. Twenty controls per app gives only a rough score for that app, so I'll report raw counts too.

**Difficult conditions.** Repeating everything in every condition would take too long. Each condition is changed on its own, with 10 controls in three apps.

| Condition | Variations |
|---|---|
| Theme | Dark and light, where the app offers both |
| Text and density | Smallest interface text; the most crowded toolbar |
| Scaling | 100%, 150%, 200% |
| Monitors | Two screens at once with **different scaling** (such as 150% and 100%), with the second on the right, then on the left. Includes a window dragged between them and one lying across both. Needs a real monitor, or the virtual display driver on your PC. |
| Movement | Moved, resized, partly covered |
| Scrolling | Target moves, then leaves the view |
| Workspace | Panels rearranged; a different workspace |
| Dialogs | A window appears over the target |

**Recovery tests.** In three apps, partway through a task: switch apps and return; change workspace; rearrange panels; stop and resume; do a step without telling Jack. Recorded: did marks disappear, did it find the right step, and did it point correctly afterwards?

**Keyboard tests.** Five tasks per app, taught by keyboard alone. Recorded: was the shortcut right for this version, did it work from the active panel, and did Jack notice the result?

### How answers are scored

| Result | Meaning |
|---|---|
| Correct | The mark is on the right control |
| **False positive** | Jack marked the wrong control, or something that isn't there |
| **Wrong position** | Jack identified the right control, but the mark misses it |
| Missed | The control was visible, but Jack declined |
| Correct refusal | The control wasn't there, and Jack declined |

False positives and wrong positions are counted separately, because they have different causes and different fixes. False positives are the worst result. A miss is always better.

Two numbers are **always shown together, for each app**:

- **Accuracy:** of the marks Jack drew, how many were correct
- **Coverage:** of the real controls it was asked for, how many it marked correctly

*Example: "Accuracy 95%, coverage 10%" means Jack is trustworthy but rarely able to point. That app must be described as mostly words and keyboard, not as "95% accurate".* Averages across apps never replace the per-app table.

**What else is recorded:** capture quality; the share of controls Windows reports; OCR accuracy; the scores above for each locating method alone and combined; position error; "did the step work?"; accuracy at each confidence level; delay; GPU memory; CPU use.

**Final test on unseen apps.** You choose two apps I haven't been told about, after improvement has stopped. Jack gets no preparation. They test understanding at the end of Phase 5. Two *different* unseen apps test a full guided task at the end of Phase 6. Once used, an app no longer counts as unseen.

### Comparing the technology

| Group | Candidates |
|---|---|
| Small vision models | `qwen3.5:4b`, `qwen3-vl:4b-instruct`, UI-Venus 1.5 2B, Holo2 4B |
| Larger vision models | `qwen3.5:9b`, `gemma4:12b-it-qat`, UI-Venus 2 9B |
| OCR | Windows OCR, RapidOCR |
| Computer vision | OmniParser detector, edge and layout detection, picture matching |
| Combinations | Windows + OCR; those + detector; those + locator model |

They run one at a time, cheapest first. If a cheap combination does the job, the large models aren't needed for it. Each large model is downloaded only if the smaller ones leave a gap, and only after you agree.

**Combined load.** Each part alone tells only half the story, so the normal chat model and the vision system are also tested **together**: chatting while a guided step is being located. Recorded: real peak GPU memory, RAM, CPU, wait for the first word, wait for a mark, model reload time, and whether the app you're using stutters. This is compared with Jack switched off.

**GPU rule:** one large model loaded at a time. OCR and image processing stay on the CPU where fast enough. Jack checks free GPU memory before loading anything.

**Goals I chose, to be revised after the first results:**

- At least 95% of the marks Jack chooses to draw are on the right control
- No marks at all for the trick questions
- Pointing takes under 3 seconds with the model loaded
- No stale mark left on screen for more than half a second
- Coverage has no pass mark yet, because nobody knows it. It is reported for every app beside accuracy.

A wrong arrow is worse than no arrow, so accuracy comes before coverage.

**Privacy during tests.** Marking correct answers means saving test pictures, which Jack itself won't do. They will use sample projects only, stay in a folder Git ignores, and be deleted when you say so. I'll ask before the first capture and before changing display scaling.

## Sources

[Capture exclusion](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) · [Accessibility security and UIAccess](https://learn.microsoft.com/en-gb/windows/win32/winauto/uiauto-securityoverview) · [UI Automation and scaling](https://learn.microsoft.com/cs-cz/windows/win32/winauto/uiauto-screenscaling) · [Per-monitor scaling](https://learn.microsoft.com/windows/win32/hidpi/dpi-awareness-context) · [Fullscreen optimisations](https://devblogs.microsoft.com/directx/demystifying-full-screen-optimizations) · [Windows OCR](https://learn.microsoft.com/uwp/api/windows.media.ocr) · [Newer Windows text recognition](https://learn.microsoft.com/windows/ai/apis/text-recognition) · [OmniParser](https://github.com/microsoft/OmniParser) · [UI-Venus 2](https://arxiv.org/pdf/2609.00028) · [UI-Venus 1.5](https://arxiv.org/html/2602.09082) · [Screen2AX](https://arxiv.org/html/2507.16704v1) · [Screen Parsing, 2021](https://arxiv.org/abs/2109.08763) · [PP-OCRv5](https://arxiv.org/abs/2603.24373) · [Resolve accessibility review, 2021](https://www.tc.columbia.edu/digitalfuturesinstitute/learning--technology/individual-tool-pages/davinci-resolve)

The Resolve review is old and found that most controls couldn't be reached with assistive technology. I found no good source on Blender. The expected behaviour of administrator apps and fullscreen overlays also needs our own tests.
