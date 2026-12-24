# Public capability inventory

Every HeyClicky capability I found in public sources, with what Jack would need to build its own version. Evidence is the [changelog](https://www.heyclicky.com/changelog) or website unless a row says otherwise. None of it was tested by me.

**Column guide.** *Access* is how a HeyClicky user reaches it. *Jack approach* is an independent design, not a description of how HeyClicky works inside. *Limit* is the main weakness to expect. Jack's improvements are in [FEATURE_COMPARISON.md](FEATURE_COMPARISON.md), using the same ID numbers.

**Words you'll see.** *UIA* (UI Automation) is the Windows system that screen readers use to get a list of the buttons and menus in an app. *Overlay* means a transparent window on top of everything. *MCP* is a standard way to plug tools into an AI.

## A. Desktop assistant and voice

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| A1 | Hold a shortcut and talk | Hotkey | Fast help without switching windows | Global Windows hotkey, local speech recognition | Shortcuts can clash with other apps |
| A2 | Typed questions | Double-tap key, or chat | When you can't talk | Quick input box | None significant |
| A3 | Cursor companion | Always visible, can be hidden | Shows state where you're looking | Small overlay window | Can distract |
| A4 | Top-of-screen island: chat, agents, settings | Hover | One home for everything | Jack's own orb and panel design | Must not copy their look |
| A5 | Resizable window with sidebar and documents | Open from island | Long conversations | Main app window | None significant |
| A6 | Spoken replies, adjustable speed (0.5x to 1.5x) | Settings | Hands-free help | Kokoro speech, offline | Fewer voices than cloud services |
| A7 | 130+ spoken languages, 30 native voices | Settings | Non-English users | Per-language local voices | Local coverage is far smaller |
| A8 | Interrupt by speaking or pressing Escape | Any time | Stops long answers | Voice detection stops playback | Speakers can trigger the mic |
| A9 | Captions while it talks | Settings | Quiet places, accessibility | Overlay captions | None significant |
| A10 | Dictation into any app, 117 languages, custom words | Shortcut | Faster than typing | Local speech recognition plus safe paste | Fewer languages; some apps block paste |
| A11 | Hands-free dictation | Double-tap | Long dictation | Same engine, toggle mode | Needs clear on/off sign |
| A12 | Stays quiet during calls and screen sharing | Automatic | Avoids embarrassment | Check whether another app is using the mic | Detection can be wrong |
| A13 | Interface in 18 languages | Settings | Non-English users | Keep text in language files from day one | Translation effort |

## B. Screen understanding

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| B1 | Answers questions about what's on screen | Ask while on it | No need to describe the problem | Window capture plus local vision model | Local models misread small text more often |
| B2 | Works with any visible app | Same | No plugins needed | UIA first, vision second | Custom-drawn apps give little UIA data |
| B3 | Reads a whole PDF, file or web page | Ask about it | Answers beyond the visible part | File text extraction; browser page text | Scanned PDFs need text recognition |
| B4 | Remembers recent screens in a conversation | Automatic | Follow-up questions | Short text notes, not images | Notes lose detail |
| B5 | Multiple monitors | Automatic | Multi-screen setups | Per-monitor coordinates | Different scaling per screen causes errors |

## C. Visual guidance

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| C1 | Points at the right control | Ask "where is" | Finding hidden buttons | UIA location, or a vision model trained for this | Wrong guesses mislead beginners |
| C2 | Rings, highlights, arrows, lines | Automatic | Shows regions | Overlay drawing | Clutter |
| C3 | Drawings follow scrolling and dragging | Automatic | Stops stale marks | Track the UIA element; hide if lost | Hard in custom-drawn apps |
| C4 | Step-by-step walkthroughs, up to 15 steps or more | Ask "walk me through" | Learning by doing | Guide engine with a saved step log | Checking completion is hard |
| C5 | Explanation cards with real photos | Automatic | Visual learners | Cards with your own or openly licensed images | Needs internet for new photos |
| C6 | 3D models you can turn and click | Ask about an object | Explaining physical things | three.js scenes from a model library or simple shapes | A small local model builds poor 3D |
| C7 | Clear all drawings; replay past ones | Button, chat | Control | Escape or "clear" removes all; saved as data | None significant |

## D. Agents and computer use

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| D1 | Background jobs started by voice | "heyclicky agent…" | Hands off long work | Agent loop with approved tools | Local models are weaker at long jobs |
| D2 | Several named agents with own memory and folder | Home | Separate projects | Agent profiles in the database | One GPU, so jobs take turns |
| D3 | Drives mouse and keyboard | Approve when asked | Repetitive tasks | UIA actions first, mouse and keys last | Fragile when apps change |
| D4 | Permission: once, always, not now | Prompt | Safety | Permission broker | Too many prompts cause blind clicking |
| D5 | Take back control instantly | Move mouse, Escape | Safety | Emergency stop hotkey | Can't undo finished actions |
| D6 | Works in your signed-in Chrome | Extension | Web tasks | Jack's own extension or a separate browser profile | Large security risk |
| D7 | Uploads files to sites | Asks once | Web forms | Ask every time | Same |
| D8 | Agent cards with plan, progress, results, retry, stop | Island | Visibility | Agent activity panel | None significant |
| D9 | Routines on a schedule | "every Monday at 9" | Repeating work | Local scheduler | Only runs while the PC is on |
| D10 | Proactive morning suggestions | Automatic, can turn off | Finds useful work | Off by default; local data only | Can annoy; privacy cost |
| D11 | Hands steps back for signing or paying | Card | Keeps risky steps human | Hard rule in Jack | None significant |

## E. Knowledge, memory and connections

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| E1 | Web lookup | Automatic | Current facts | Replaceable search provider | Free search is less reliable |
| E2 | Memory of you and your preferences | Automatic; can ask it to forget | Less repetition | Local memory you can see and edit | Wrong memories |
| E3 | 100+ connected apps (Gmail, Notion and others) | Settings | Work across services | MCP connectors, one at a time | Each needs setup; hosted ones need internet |
| E4 | Add your own MCP tools | Settings | Extensibility | MCP client | Untrusted tools are risky |
| E5 | Several accounts per app | Settings | Work and personal | Labelled accounts | Later |
| E6 | Makes documents, tables, files | Ask an agent | Finished output | File tools inside a chosen folder | Quality depends on the model |
| E7 | Next-step suggestions after answers | Buttons | Keeps you moving | Two or three local suggestions | Uses extra model time |
| E8 | Skills (removed for now), shared team skills | Paused | Reusable know-how | Jack skill folders | They paused it, so design carefully |

## F. Product and business

| ID | Capability and behaviour | Access | Problem it solves | Jack approach | Limit |
|---|---|---|---|---|---|
| F1 | Guided first-run tour | First launch | Learning the app | Setup for mic, models and privacy | None significant |
| F2 | Automatic updates | Background | Stays current | Manual at first | Safe updates need signing keys |
| F3 | Settings by voice | Ask | Easy control | Settings exposed as tools | Privacy settings stay manual |
| F4 | Accounts, plans, usage limits, referrals, teams | Website | Their business | Not needed | Not applicable |

## Not found

I looked for these and found no public evidence that HeyClicky has them: a wake phrase, offline use, local models, a structured course system with exercises and progress, or a user-editable memory page. They may exist without being advertised.
