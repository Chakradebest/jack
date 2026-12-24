# Model selection for your laptop

## The rule that matters most

**GPU memory (16 GB) is the limit, and your creative apps use it too.** A model that fills the card looks impressive until After Effects opens. So Jack's daily model should use roughly half the card.

*Parameters ("9B" = 9 billion) roughly indicate a model's size. "Quantised" means compressed: much smaller, slightly less accurate.*

## Measured on your laptop, 22 December 2026

The only model installed was `qwen2.5-coder:14b` (9 GB), so I measured that.

| Test | Result |
|---|---|
| First answer after a cold start | **70.6 seconds** (44 s loading, the rest warming up) |
| Speed once loaded | **70 tokens per second** (a token is about ¾ of a word) |
| Wait for the first word once warm | Under 0.1 seconds, with a short question |
| GPU memory used | 10.4 of 16.3 GB |

It was one session with short text questions, so treat it as a guide. The lesson is clear, though: speed is fine once loaded, but **a cold start would ruin "Hey Jack"**. Jack should keep a model ready, show "Waking up…" when it can't, and never pretend to be listening while it loads. Later cold starts may be faster; I'll measure that properly.

## Recommended set

Sizes are downloads from [Ollama's library](https://ollama.com/library). Real memory use is higher, often by 1 to 3 GB. **None of these has been tested on your laptop yet.**

| Job | First choice | Size | Backup |
|---|---|---|---|
| Daily chat, vision and tools | `qwen3.5:9b` | 6.6 GB | `gemma4:12b-it-qat`, 7.2 GB |
| Creative mode, when apps need the GPU | `qwen3.5:4b` | 3.3 GB | `qwen3-vl:4b-instruct`, 3.3 GB |
| Harder text questions | `gpt-oss:20b` | 14 GB | Daily model with thinking on |
| Coding help | `qwen2.5-coder:14b`, already installed | 9 GB | `qwen3.5:9b` |
| Locating controls | UI-Venus 2 9B | 5.9 GB, plus 0.9 GB for vision | UI-Venus 1.5 (2B or 8B), Holo2 4B |
| Memory search | `qwen3-embedding:0.6b` | 0.6 GB | `embeddinggemma` |
| Speech to text | Parakeet TDT 0.6B v3 | small, on CPU | Whisper large-v3-turbo |
| Voice | Kokoro-82M | small, on CPU | Piper voices |
| Wake word | sherpa-onnx keyword spotter | tiny, on CPU | Custom LiveKit model |

**Why one model for chat and vision?** Swapping models costs seconds each time. One resident model that does both feels faster than two better ones that take turns.

**Language note.** Parakeet covers 25 European languages. Hindi, Telugu, Arabic, Chinese and others need Whisper.

## Too big for this card

| Model | Size | Problem |
|---|---|---|
| `gemma4:26b-a4b-it-qat` | 16 GB | No room left; part would run on the slower CPU |
| `qwen3.6:27b` | 17 GB | Same |
| `qwen3.6:35b` | 23 GB | Same |

They may still run slowly. Worth a later experiment, not a default.

## Memory budget (estimates)

| Mode | GPU | Leaves for other apps |
|---|---|---|
| Everyday | Daily model, about 8 to 9 GB | about 7 GB |
| Creative | Small model, about 4 to 5 GB | about 11 GB |
| Deep thinking | Large model, about 14 to 15 GB | about 1 GB |
| Asleep | 0 | everything |

## How we'll choose

The locator models are tested first, in Phase 1.5. Before Phase 3 finishes, each daily-model candidate runs the same small test built from *your* work:

1. 20 beginner questions about your creative apps, checked for invented menu names
2. 20 screenshots with questions
3. The [universal vision test](UNIVERSAL_VISUAL_INTELLIGENCE.md#tests): 160 real controls, 40 trick questions and 80 understanding questions across eight apps
4. 15 tool-use tasks
5. First-word delay, speed, GPU memory and CPU use, both alone and with After Effects open

Published scores help narrow the list. On ScreenSpot-Pro, a hard button-finding test, UI-Venus 1.5 is reported at 68.4% for the 8B model and 57.7% for the 2B. So **even specialised models miss about a third of the time on hard screens**, which is why Jack cross-checks. Zooming in is reported to raise the 8B model to 73.9%.

**Newer first choice: UI-Venus 2 9B**, reported at 73.0%. The 27B version scores only slightly higher (74.1%) and is too big for your card. These are the makers' own figures.

**The catch is memory.** The daily model and a 9B locator together would nearly fill the card. UI-Venus 2 9B is built on Qwen3.5 9B, the daily model's family, so Phase 1.5 will test whether **one model can do both jobs**. If it can't, Jack will swap models or use a smaller locator.

## Ollama or LM Studio?

**Ollama.** It works on your PC now, and it's open source. LM Studio's command-line tool is present, but it reported no working installation. It can be an optional second provider.

## Sources

Ollama: [qwen3.5](https://ollama.com/library/qwen3.5/tags), [gemma4](https://ollama.com/library/gemma4/tags), [gpt-oss](https://ollama.com/library/gpt-oss/tags), [qwen3-vl](https://ollama.com/library/qwen3-vl/tags), [qwen3.6](https://ollama.com/library/qwen3.6/tags), [qwen3-embedding](https://ollama.com/library/qwen3-embedding/tags) · [Parakeet](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) · [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) · [UI-Venus 1.5 report](https://arxiv.org/pdf/2602.09082v2) · [UI-Venus 2 report](https://arxiv.org/pdf/2609.00028) · [UI-Venus 2 9B, compressed](https://huggingface.co/bartowski/UI-Venus-2-9B-GGUF) · General comparisons, treated cautiously because they disagree: [VDF](https://vdf.ai/blog/best-local-llm-by-vram/), [BetterClaw](https://www.betterclaw.io/blog/best-local-llm-16gb-vram-32gb-ram)
