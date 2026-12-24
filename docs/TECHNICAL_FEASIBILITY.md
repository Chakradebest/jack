# Technical feasibility

## Your computer, checked 22 December 2026

| Item | Found |
|---|---|
| CPU, RAM | Core Ultra 9 275HX; 31.4 GB usable, 13.9 GB free at the time |
| GPU | RTX 5080 Laptop, 16.3 GB, driver 621.40 |
| Windows | 11 Pro, build 26300 |
| Display | 2560 × 1600, 240 Hz |
| Disk | 625 GB free |
| Installed | Git 2.52, Node 24.13, Python 3.12, uv, Ollama 0.40.25, VS Code, CMake, FFmpeg, WebView2 |
| Missing for Tauri | **Rust** and **Microsoft C++ Build Tools** |
| Missing, optional | Docker (only for one web-search option), GitHub CLI (not needed) |
| Creative apps | Photoshop 27.7, After Effects 26.2.1, Premiere 26.2.2, Resolve 21.0.3, Blender 5.0 |

A "Virtual Display Driver" is also installed. It may appear as an extra monitor, so Jack must cope with it.

## How hard is each part?

| Part | Confidence | Main risk |
|---|---|---|
| App, interface, orb | High | Glass effects may conflict with transparent windows |
| Local chat | High | Cold start of up to 70 seconds, as measured |
| Voice in and out | High | Room echo when using laptop speakers |
| "Hey Jack" | Medium | False alarms; "Jack" is short and common |
| Screen questions | Medium | Small text on a 2560 × 1600 screen |
| Pointing in normal Windows apps and browsers | Medium to high | Some controls have no names |
| Explaining any visible app | Medium to high | Depends on small text and how well the model knows the app |
| Understanding how panels relate in professional apps | Medium to low | Dense timelines and node graphs; little ready-made technology |
| Highlighting the right *area* in any visible app | Medium | Crowded screens |
| Pointing at the exact control in Adobe, Resolve, Blender | **Low to medium** | They may report few controls to Windows, so Jack must rely on sight |
| Checking that you finished a step | Medium | Some actions change very little on screen |
| Learning Studio | Medium to high | Lesson quality takes real writing effort |
| Memory | High | Deciding what is worth keeping |
| Free web search | Medium | Free sources can block or break |
| Agents controlling the PC | **Low to medium** | Local models lose track in long tasks |
| Making 3D models on request | **Low** | Quality; use ready-made models |

## Creative app connections (optional, Phase 11)

None of these is needed for Jack to explain an app or guide you through it. They add accuracy and automation.

| App | Official route | Notes for you |
|---|---|---|
| **Photoshop** | UXP plugins and scripts | Mature. Best first choice. |
| **After Effects** | ExtendScript today; UXP documented as beta | Start with ExtendScript |
| **Premiere** | UXP, since late 2025 | Older ExtendScript still supported per the community scripting guide |
| **DaVinci Resolve** | Python and Lua scripting; built-in MCP server in Studio 21.1 | **From 21.1, Python scripting is reported to need the paid Studio edition.** You use the free edition, version 21.0.3. Updating would not affect Jack's teaching, only optional scripting. |
| **Blender** | Full Python API; official MCP server from Blender Lab | The MCP server is reported to need Blender 5.1+. You have 5.0. The Python API works now. |
| **Figma** | Plugin API, MCP server | The free plan is reported to allow about 6 MCP calls a month, so a plugin is the better route |

## Experiments before relying on the risky parts

These are throwaway tests, called *spikes*. Each answers one question.

| # | Question | Pass mark | If it fails |
|---|---|---|---|
| S1 | Can a transparent, click-through overlay sit over normal, fullscreen and administrator windows, on each monitor, without slowing them? | No visible lag; clicks pass through; every limit written down | Draw the overlay with native Windows code |
| S2 | Does "Hey Jack" work without training? | 9 of 10 heard; under 1 false alarm in 8 hours | Train a custom model |
| S3 | What can capture, Windows' control list and OCR each read in eight unrelated apps? | A results table per app | Lean on whichever layer works |
| S4 | Can Jack locate controls by sight, and decline when unsure? | At least 95% of the marks it chooses to draw are right; none for controls that don't exist | Highlight areas and guide in words |
| S5 | Do marks stay correct through scaling, moving, resizing, scrolling and interface changes? | Follows, or disappears within half a second, including on two monitors with different scaling | Redraw only when the window is still |
| S7 | Can Jack tell what each panel is for and how elements relate? | At least 80% of understanding questions right; says so when it can't tell | Use simpler region descriptions and ask you more often |
| S8 | Does Jack recover from app switches, workspace changes, moved panels and interrupted lessons? | Right step and right target in at least 9 of 10 tries; no marks left over the wrong app | Ask you which step you're on |
| S9 | Can Jack teach by keyboard when pointing is unreliable? | Shortcuts are right for the installed version in at least 95% of tasks | Words and region highlights |
| S6 | Can the chat model and vision system run together, and beside After Effects? | No out-of-memory errors; real memory and delays written down | Creative mode uses the small model or the CPU |

S3, S7, S4 and S5 test Jack's foundation, so they come first, in that order, in Phase 1.5 with S1 and S2. S6 (combined load), S8 and S9 follow in Phase 1.5, using a simple test version. S6 is repeated beside After Effects in Phase 5. Methods are in the [test plan](UNIVERSAL_VISUAL_INTELLIGENCE.md#tests).

## Free web search

| Option | Cost | Verdict |
|---|---|---|
| Unofficial DuckDuckGo access | Free, no key | Easy start, may break |
| SearXNG on your PC | Free, needs Docker or similar | More reliable, more setup |
| Brave, Tavily and similar | Key required, limited free use | Optional; may ask for a card |

Start with the first, keep it swappable, and tell you clearly when it fails.

## Not realistic for now

- Matching the largest cloud models on long, unattended jobs
- Instant, exact pointing in every app. Best-effort help in every *visible* app is the goal; see the [known limits](UNIVERSAL_VISUAL_INTELLIGENCE.md#known-limits).
- 130 natural-sounding languages offline
- Reliable 3D generation of any object

## Sources

[Adobe UXP for After Effects](https://developer.adobe.com/after-effects/uxp/) · [Adobe UXP for Premiere](https://developer.adobe.com/premiere/uxp/) · [Premiere scripting guide](https://ppro-scripting.docsforadobe.dev/print_page/) · [Resolve 21.1 changes, CineD](https://www.cined.com/davinci-resolve-21-1-released-ai-assistant-integration-via-mcp-individual-hdr-trims-and-python-scripting-moves-to-studio/) · [Blender connector](https://claude.com/connectors/blender) · [Figma MCP limits](https://developers.figma.com/docs/figma-mcp-server/rate-limits-access/) · [Windows capture border](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired) · [Tauri click-through limits](https://github.com/tauri-apps/tauri/issues/9250) · [Free search options](https://www.bitdoze.com/free-web-search-api/)
