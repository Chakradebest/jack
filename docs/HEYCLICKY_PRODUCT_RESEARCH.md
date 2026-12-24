# HeyClicky product research

Research date: 22 December 2026.

**How this was done.** I read HeyClicky's public website, changelog, trust page and privacy policy, the titles on its YouTube channel, third-party reviews, and the public Clicky source code. I did not install or run HeyClicky, sign in, watch the videos in full, or inspect the app itself. So "the changelog says it does X" means exactly that, and not "I saw it work".

## Evidence labels used in all the documents

| Label | Meaning |
|---|---|
| **[Vendor]** | HeyClicky's own site says so |
| **[Code]** | I read it in the open-source Clicky code (the April 2026 version, not today's product) |
| **[Third party]** | A review or directory says so |
| **[Measured]** | I measured it on your laptop |
| **[Assumption]** | My reasoning, not confirmed |

## What HeyClicky is

- An "AI buddy" for Mac (14.2 or later) and Windows 10/11, made by Humansongs, Inc. [Vendor]
- It began as **Clicky**, an open-source Mac app. In April 2026 the author said new work would be private, and the old code stays MIT-licensed. [Code: README]
- The first Windows version came out in autumn 2026. The newest changelog entry I read is 1.1.7, dated 21 November 2026. [Vendor]
- It is cloud-based and needs an account. Free plan with a daily limit; Pro $20/month; Max $100/month; less if paid yearly. [Vendor]

## How a person uses it

1. **Activation.** Hold a keyboard shortcut and talk, or type. The site consistently describes a hotkey. **I found no evidence of an always-listening wake phrase.** "heyclicky agent" is something you say *after* pressing the hotkey, to start a background job. [Vendor]
2. **Appearance.** A small cursor companion plus a "notch" or floating island at the top centre of the screen. The island holds chat, agents and settings. [Vendor]
3. **Screen context.** It looks at the screen when you press the hotkey. [Vendor]
4. **Answer.** It speaks, and can draw circles, arrows, cards with photos, and rotatable 3D models on screen. [Vendor]
5. **Walkthroughs.** Step-by-step guidance that watches for your click and moves on. The step budget was raised from 5 to 15 in an earlier release. [Vendor]
6. **Driving.** With permission it moves the mouse and types. Moving the mouse, talking or pressing Escape gives control back. [Vendor]
7. **Agents.** Larger jobs run in the background as named agents with a card, a plan, files and follow-ups. [Vendor]

## What happens to the user's data

| Topic | What HeyClicky says |
|---|---|
| Screenshots | Not stored on its servers. Its AI providers "may keep them briefly". |
| Conversations | Kept while you have an account, for memory |
| AI providers | OpenAI, Anthropic, Google; Cerebras, Groq and Deepgram for dictation |
| Search providers | Exa, Brave, Google, Wikipedia |
| Connected apps | Access is held by Composio |
| Analytics and ads | PostHog and Sentry in the product; Meta, Google, LinkedIn and X pixels on the website |
| Certifications | No SOC 2 or ISO 27001 yet |

All rows: [Vendor]. This is the clearest place where Jack can be different: the same help with nothing leaving the laptop.

## Lessons from their changelog

The changelog lists real bugs they had to fix. These are free lessons for Jack. All [Vendor].

| Their problem | What Jack should do |
|---|---|
| Drawings went stale when the page scrolled | Tie each highlight to a real UI element and re-check its position; hide it if it can't be found |
| Bluetooth headphones cut off the start of replies | Start the audio stream early and play a moment of silence first |
| A stuck microphone left voice silently dead | Watch for a dead microphone and tell the user |
| Idle CPU as high as 45% on some Macs | Set an idle CPU limit and measure it in every phase |
| Tracking app activity made users uneasy, so they removed it | Never track activity in the background |
| Walkthroughs lost the goal or repeated steps | Keep a written log of the goal and finished steps, outside the model's memory |
| Routines retried forever | Stop after three failures and say why |
| Their overlay made window screenshots come out blank | Test screenshots and screen sharing with Jack's overlay on |
| Dictating in a terminal could run commands | Remove line breaks before typing into a terminal |

## Demonstrated or only claimed?

- **Claimed in detail by the vendor:** everything in [PUBLIC_CAPABILITY_INVENTORY.md](PUBLIC_CAPABILITY_INVENTORY.md) marked [Vendor]. The site and changelog include videos for the main ones (drawing, driving, agents, dictation, Windows), but I did not watch and verify them.
- **Visible in code:** voice question, screenshot, spoken reply and pointing, in the old open-source version.
- **Not verified by anyone I found:** how often pointing lands on the right control. Reviewers warn it can miss. HeyClicky publishes no accuracy figure that I found.

## What I could not find out

- HeyClicky's private architecture. I did not look for it and make no claims about it.
- Independent speed or accuracy tests.
- Reddit or Hacker News discussions. My searches returned none. One review site quotes a single user calling it slow in July 2026, which is only one person.
- Some reviews are written by competing products, so I gave their opinions little weight.

## Sources

- [HeyClicky home](https://www.heyclicky.com/), [for Windows](https://www.heyclicky.com/for-windows), [for Mac](https://www.heyclicky.com/for-mac)
- [Changelog](https://www.heyclicky.com/changelog), [Trust page](https://www.heyclicky.com/trust), [Privacy policy](https://www.heyclicky.com/privacy-policy)
- [HeyClicky on YouTube](https://www.youtube.com/@HeyClicky/videos)
- [Clicky source code](https://github.com/farzaa/clicky)
- Reviews: [The Rundown](https://www.therundown.ai/tools/clicky), [Hokai](https://hokai.io/hub/tools/heyclicky), [Koiscribe](https://koiscribe.com/blog/heyclicky-review), [Toolfolio](https://toolfolio.com/tools/heyclicky)
