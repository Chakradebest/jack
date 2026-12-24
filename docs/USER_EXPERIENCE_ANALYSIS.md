# User experience analysis

Based on HeyClicky's public pages and the open-source Clicky code. I did not use the product, so the feel of it is unverified.

## What makes the idea good

1. **You never leave your work.** Help comes to the app you're in. A chatbot makes you describe the problem; this can see it.
2. **Talking is quicker than typing when your hands are busy**, for example in Photoshop.
3. **Pointing beats describing.** "Third icon, left toolbar" is slower than an arrow.
4. **One place for everything.** Their changelog shows they once had two panels and removed one because it caused confusion and bugs.

## The journey, moment by moment

| Moment | HeyClicky (public sources) | Jack's design decision |
|---|---|---|
| Wake | Hold a shortcut | "Hey Jack" **or** hold a shortcut. Both always available. |
| Listening | A "Listening" strip | The orb changes shape, colour and text. Never colour alone. |
| Thinking | A "Thinking" strip | Same, plus "Looking at Photoshop" whenever a screenshot is used |
| Answer | Voice, captions, drawings | Voice and text together; the first sentence is spoken before the rest is ready |
| Pointing | Cursor flies to the target | A highlight with a confidence level. "I'm not certain" is shown plainly. |
| Interrupt | Talk, move the mouse, Escape | Same idea, plus one emergency stop key for everything |
| Done | Next-step buttons | Two or three next steps, easy to turn off |

## Three problems Jack should avoid

**Guessing with confidence.** In the open-source code, the AI estimates a pixel position from a screenshot and the cursor flies there. Nothing checks whether a button is really at that spot. For a beginner, a confident wrong arrow is worse than no arrow.

**Too many surprises.** They launched proactive agents, users felt uneasy, and they removed the feature and its activity tracking before bringing back a redesigned version. Jack's proactive features will be off until you turn them on.

**Teaching without a course.** Walkthroughs solve today's problem. I found no public sign of lessons, exercises or progress tracking. That is the gap Jack's Learning Studio fills.

## Jack's experience principles

1. If Jack can hear or see, it shows that it can.
2. Say what is certain and what is a guess.
3. Teach first. Do it for you only when you ask.
4. One key stops everything.
5. Quiet when idle: small, still, and using almost no power.
6. If something fails, say what failed and what to try.
