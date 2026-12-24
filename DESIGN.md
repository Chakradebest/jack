# Jack's design rules

**Scene:** someone creative working in Resolve, After Effects or Blender. Jack stays out of the way until asked, and is never louder than the work.

**Idea:** a teacher with a pointer, not a chat window. Jack points at the real button in the real app, says one short thing, and waits.

**Signature:** the pointer. One solid colour, a white edge, and a tag of the same colour beside it. The tip always sits exactly on the target.

## The parts

| Part | Where | When |
|---|---|---|
| Icon | By the clock | Always. Grey means the microphone is closed, a blue dot means it is listening |
| Bar | Just above the taskbar, on the right | Only while asking, answering or teaching |
| Pointer | Over the app being taught | Only during a lesson |
| Window | Its own window | Only when opened: conversations, Learn, Memory, Settings and Help |

## Colour

A theme is three colours: surface, text and main button. `src/themes.ts` works out the rest, so every theme keeps the same meanings:

| Name | Means |
|---|---|
| ground, raised, hover | Surfaces |
| ink, soft | Text, and quieter text |
| primary | The one main button |
| action | Focus and selection |
| seeing | Jack holds a picture |
| thinking | The model is working |
| stop | Stop and delete |
| jack | The pointer. Chosen separately, any colour at all |

`npm test` checks every theme: main text at least 7 to 1, everything else at least 4.5 to 1. Text on the pointer turns black or white by itself, whichever is easier to read.

A colour never appears without its meaning, and state is always written in words too. No gradients or glows.

## Characters and icons

Every character is one solid shape on the same grid, with its tip at the same point, so pointing stays exact whichever is chosen. All are drawn for Jack. None is taken from another product.

## Type and space

Segoe UI Variable, Windows' own typeface. Sizes 12, 13, 14, 16 and 20 px. Two weights. Text lines up to 68 characters. Spacing in steps of 4 px. Controls are 32 px high.

## Motion

Only to show a change of state, 120 to 200 ms. The pointer is the exception: it travels like a hand, so the eye can follow it. Reduced motion removes movement.

## Words

Buttons say what happens ("Remove picture", "Delete conversation"). Errors say what to do next. Sentence case.
