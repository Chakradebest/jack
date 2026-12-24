# Feature comparison: HeyClicky and Jack

IDs match [PUBLIC_CAPABILITY_INVENTORY.md](PUBLIC_CAPABILITY_INVENTORY.md). Phases match [DEVELOPMENT_ROADMAP.md](DEVELOPMENT_ROADMAP.md).

**Nothing is built yet.** This table is a plan.

Status words:
- **Planned**: straightforward and scheduled
- **Implementable**: known methods, needs real work
- **Limited**: possible, but noticeably weaker than a cloud product
- **Research**: needs an experiment before I can promise it
- **Infeasible**: not realistic for a free, local app at present

## Capabilities both have

| ID | Reference capability | Jack implementation | Jack improvement | Status | Phase |
|---|---|---|---|---|---|
| A1 | Hold-to-talk | Global hotkey | Plus an offline "Hey Jack" | Planned | 4 |
| A2 | Typed questions | Quick input box | Works with no internet | Planned | 3 |
| A3 | Cursor companion | Jack orb | Shows exactly what Jack can hear and see | Planned | 2 |
| A4 | Top-of-screen home | Orb that expands into a panel | Original design, place it anywhere | Planned | 2 |
| A5 | Resizable window | Main window | Lessons, memory and models in one place | Planned | 2 |
| A6 | Spoken replies | Kokoro | Offline and unlimited | Implementable | 4 |
| A7 | 130+ languages | English first, then languages you choose | Offline for supported languages | Limited | 4+ |
| A8 | Interrupt speech | Voice detection | Also the word "stop" | Implementable; Research with loud speakers | 4 |
| A9 | Captions | Overlay captions | On from the start | Planned | 4 |
| A10, A11 | Dictation | Local speech recognition | Audio never leaves the laptop | Implementable; Limited languages | 4 |
| A12 | Quiet on calls | Detect microphone use | You choose the apps | Implementable | 4 |
| A13 | 18 interface languages | Text kept in language files | Easy to add yours | Planned (English first) | 2 |
| B1 | Screen questions | Capture plus vision model | Preview of what Jack sees | Implementable; Limited on tiny text | 5 |
| B2 | Any visible app | Windows control list and vision together | No integration needed; reads real button names when available | Implementable | 5 |
| B3 | Whole documents | Text extraction | Answers cite the page | Implementable | 9 |
| B4 | Recent-screen memory | Text notes in RAM | Cleared when the task ends | Planned | 5 |
| B5 | Multiple monitors | Per-screen coordinates | None | Implementable | 5 |
| C1 | Pointing | Real control position first, vision second | Shows how sure it is, or doesn't point | Research for custom-drawn apps | 6 |
| C2 | Rings, arrows, highlights | Overlay | Clean single-focus style | Planned | 6 |
| C3 | Marks follow scrolling | Track the control | Vanishes rather than pointing wrong | Limited; Research in Adobe apps | 6 |
| C4 | Walkthroughs | Guide engine with step log | Hints first, answer later | Implementable | 6 |
| C5 | Photo cards | Cards | Openly licensed images, with credit | Implementable | 7 |
| C6 | 3D explanations | Ready-made models and simple shapes | Could open the model in Blender | Limited; generating any object is Infeasible locally at good quality | 7+ |
| C7 | Clear and replay | Escape or "clear" | Saved into lessons | Planned | 6 |
| D1 | Background jobs | Agent loop | Shows its plan first | Limited by local model skill | 10 |
| D2 | Named agents | Agent profiles | Each has its own permissions | Implementable; one heavy job at a time | 10 |
| D3 | Drives the PC | Control actions, then mouse and keys | Teaches instead, if you prefer | Limited; Research | 10 |
| D4 | Permissions | Permission broker | One page showing every permission | Planned | 2 onward |
| D5 | Take back control | Emergency stop key | Tested in every release | Planned | 2 onward |
| D6 | Signed-in browser | Separate Jack browser profile first | Safer: can't touch your logins | Limited | 10 |
| D7 | Upload files | Ask each time | Shows the exact file and site | Implementable | 10 |
| D8 | Agent cards | Activity panel | Full history, exportable | Planned | 10 |
| D9 | Routines | Local scheduler | Stops after 3 failures | Implementable | 10 |
| D10 | Morning suggestions | Off by default | Uses only data you pick | Research | 12 |
| D11 | Hands back payments | Hard rule | Jack never types passwords or cards | Planned | 10 |
| E1 | Web lookup | Swappable search | Always shows links | Implementable; free search is less reliable | 9 |
| E2 | Memory | Local database | Asks first; view, edit, export, delete | Planned | 8 |
| E3 | 100+ connected apps | A few, through MCP | You choose; access stays on your PC where possible | Limited | 12 |
| E4 | Custom MCP tools | MCP client | Permission per tool | Implementable | 12 |
| E5 | Several accounts | Labels | None | Implementable | 12 |
| E6 | Creates files | Tools limited to one folder | Preview and undo | Implementable | 10 |
| E7 | Next steps | Short suggestions | Linked to your lessons | Planned | 7 |
| E8 | Skills | Skill folders | Readable text you can edit | Implementable | 11 |
| F1 | Tour | Setup guide | Tests your mic, GPU and models | Planned | 13 |
| F2 | Updates | Manual, then automatic | You decide when | Implementable | 13 |
| F3 | Settings by voice | Settings tools | Privacy switches stay manual | Implementable | 8 |
| F4 | Plans and billing | None | Free, no account | Not needed | n/a |

## What Jack adds

| Jack addition | Why it matters | Status | Phase |
|---|---|---|---|
| Runs fully on your laptop | No bill, private, works offline | Implementable | 3 to 6 |
| "Hey Jack" wake phrase | Truly hands-free | Implementable; false alarms need testing | 4 |
| Learning Studio | Courses, exercises, review, progress | Implementable; review quality is Limited | 7 |
| Model centre | Pick, compare and remove models | Planned | 3 |
| Creative mode | Uses a small model so After Effects and Resolve keep their GPU memory | Research | 5 |
| Verified pointing | Never pretends to be sure | Research | 6 |
| Privacy dashboard | See every use of mic, screen and internet | Planned | 2 onward |
| Universal tutoring | Guides you step by step in any visible app, without an integration | Research (accuracy varies by app) | 5 to 7 |
| Direct app skills (optional) | Reads your real Photoshop layers instead of guessing from pixels | Implementable per app | 11 |

## Where HeyClicky will stay ahead

It uses large cloud models. Jack's local models will be weaker at long agent jobs, reading tiny screen text, building 3D objects, and rare languages. Jack can win on privacy, cost, teaching, and depth in your creative apps. It should not promise to win everywhere.

An optional cloud model could be connected later for hard tasks. It would be off by default, clearly marked, and might cost money.
