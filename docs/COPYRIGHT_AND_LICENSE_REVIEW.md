# Source, copyright and licence review

This covers both `SOURCE_AND_LICENSE_REVIEW.md` (your Part 4) and `COPYRIGHT_AND_LICENSE_REVIEW.md` (your Part 20). They ask for the same information, so I kept one file. This is a practical engineering review, not legal advice.

## Clicky and HeyClicky

| Item | Status | Jack's rule |
|---|---|---|
| Open-source Clicky code | MIT licence, copyright 2026 Farza. Reuse is allowed if the notice is kept. | Not using any of it |
| Images, sounds and logos in that repository | Some appear to belong to others (Google and Discord logos, a photo, sound files). An MIT licence can't grant rights its author doesn't own. | Never use |
| HeyClicky app, name, mascot, designs, text | Private and protected | Never copy. No notch-style home, no blue triangle cursor, no lookalike characters or wording. |

General ideas such as "hold a key and talk" or "an arrow pointing at a button" are common in software. Jack builds its own version of them. Adding extra features doesn't make copying allowed, so independence is a rule here, not a detail.

## Components Jack plans to use

Licences were read from GitHub or Hugging Face on 22 December 2026, except rows marked *check*.

| Component | Used for | Licence | Notes |
|---|---|---|---|
| Tauri 2 | App framework | Apache-2.0 / MIT | |
| React, TypeScript, Tailwind | Interface | MIT / Apache-2.0 / MIT | *check* at install |
| lucide-react | Icons | ISC | |
| cpal, reqwest, tokio, serde, base64, windows, rusqlite | Engine building blocks | MIT and/or Apache-2.0 | |
| Ollama | Runs AI models | MIT | Each model has its own licence |
| sherpa-onnx | Wake word, speech in, speech out | Apache-2.0 | Models licensed separately |
| Silero VAD | Detects speech | MIT | |
| windows-capture | Screen capture | MIT | |
| uiautomation (Rust) | Reads app controls | Apache-2.0 | |
| RapidOCR | Reads text on screen | Apache-2.0 | Candidate, alongside Windows' own OCR. *Check* the licence of the PP-OCR models it includes. |
| sqlite-vec | Memory search | Apache-2.0 / MIT | |
| MCP Rust SDK | Plugins | MIT moving to Apache-2.0 | |

| Model | Used for | Licence |
|---|---|---|
| Qwen3.5 4B and 9B, Qwen3-VL | Chat and vision | Apache-2.0 (9B and VL confirmed; 4B *check*) |
| Gemma 4 12B | Alternative chat and vision | Apache-2.0 |
| gpt-oss 20B | Text reasoning | Apache-2.0 |
| UI-Venus 2 9B | Finding controls in images | Apache-2.0 on the compressed copy's page; the original page shows no licence tag, so *check* before download |
| UI-Venus 1.5, Holo2 4B/8B | Finding controls in images | Apache-2.0 |
| OmniParser `icon_detect_v3` | Finds icons and buttons | MIT per its model card; *check* the file itself before download |
| Qwen3-Embedding 0.6B | Memory search | Apache-2.0 |
| Kokoro-82M | Voice | Apache-2.0 |
| Parakeet TDT 0.6B v3 | Speech to text | CC-BY-4.0, so Jack must credit NVIDIA |
| Whisper large-v3-turbo | Speech to text, more languages | MIT |
| sherpa-onnx wake-word model (gigaspeech, 3.3M) | "Hey Jack" | In use for personal testing. Licence still to *check* before sharing Jack |

## Avoid or handle with care

| Item | Why |
|---|---|
| openWakeWord's ready-made models | CC BY-NC-SA: non-commercial only. Its *code* is Apache-2.0. |
| Picovoice Porcupine | Users report free keys stopped on 30 June 2026 |
| LiveKit WakeWord training | Free to run, but training needs a cloud account and free credits |
| MCP for Blender (community) | GPL-3.0. Fine to run as a separate program; don't copy its code into Jack. |
| SearXNG | AGPL-3.0. Fine to run separately; don't embed it. |
| OmniParser's original icon detector | AGPL-3.0. Use only the newer MIT version. |
| Voice cloning | Never clone a real person's voice without permission |

## Rules from here on

1. Every new component gets a row here before it is installed.
2. A `THIRD_PARTY_NOTICES` file ships with Jack.
3. Jack's icons, sounds and visuals are original or openly licensed.
4. You haven't chosen a licence for Jack itself. Until you do, it stays private and all rights are yours.

## Sources

[Clicky licence](https://github.com/farzaa/clicky/blob/main/LICENSE) · [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) · [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) · [Parakeet](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) · [openWakeWord models](https://huggingface.co/davidscripka/openwakeword) · [LiveKit WakeWord](https://github.com/livekit/livekit-wakeword) · [Picovoice key shutdown, user report](https://community.home-assistant.io/t/fyi-picovoice-confirmed-free-tier-accesskeys-will-stop-working-after-june-30-2026/1012744) · [UI-Venus 8B](https://huggingface.co/inclusionAI/UI-Venus-1.5-8B) · [Holo2 4B](https://huggingface.co/Hcompany/Holo2-4B)
