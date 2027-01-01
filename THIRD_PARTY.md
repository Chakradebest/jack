# Made by others

Jack is built with open-source work by many people. None of the models are included in this repository; Jack downloads them the first time it opens.

## Models

| Model | Used for | Licence |
|---|---|---|
| Qwen 3.5 [9B](https://huggingface.co/lmstudio-community/Qwen3.5-9B-GGUF) and [4B](https://huggingface.co/lmstudio-community/Qwen3.5-4B-GGUF), Alibaba, converted by LM Studio's community | Thinking and seeing | Apache-2.0 |
| [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), NVIDIA, converted by the sherpa-onnx project | Understanding speech | CC-BY-4.0 |
| [Pocket TTS](https://huggingface.co/kyutai/pocket-tts), Kyutai, in the [ONNX version](https://github.com/k2-fsa/sherpa-onnx/releases/tag/tts-models) of sherpa-onnx. Optional, only for your own voice | Speaking like a recording | CC-BY-4.0 |
| [Kokoro 82M](https://huggingface.co/hexgrad/Kokoro-82M), hexgrad | Speaking | Apache-2.0 |
| [Silero VAD](https://github.com/snakers4/silero-vad), Silero | Noticing speech | MIT |
| sherpa-onnx wake-word model, trained on GigaSpeech | "Hey Jack" | Its README says Apache-2.0. GigaSpeech's own terms for the training recordings were not checked |

## Main libraries

| Library | Licence |
|---|---|
| [llama.cpp](https://github.com/ggml-org/llama.cpp), which runs the AI. Its built program is inside the installer | MIT |
| [Tauri](https://tauri.app) and its plugins | MIT or Apache-2.0 |
| [React](https://react.dev) | MIT |
| [Lucide](https://lucide.dev) icons | ISC |
| [Tailwind CSS](https://tailwindcss.com), [Vite](https://vite.dev), [Vitest](https://vitest.dev) | MIT |
| [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) | Apache-2.0 |
| [cpal](https://github.com/RustAudio/cpal) | Apache-2.0 |
| [windows-rs](https://github.com/microsoft/windows-rs) | MIT or Apache-2.0 |
| [windows-capture](https://github.com/NiiightmareXD/windows-capture) | MIT |
| [uiautomation](https://github.com/leexgone/uiautomation-rs) | Apache-2.0 |
| On Mac and Linux: [xcap](https://github.com/nashaofu/xcap) (Apache-2.0), [enigo](https://github.com/enigo-rs/enigo) (MIT), [keyring](https://github.com/open-source-cooperative/keyring-rs), [x11rb](https://github.com/psychon/x11rb), [objc2](https://github.com/madsmtm/objc2) | MIT or Apache-2.0, unless noted |
| [Tesseract](https://github.com/tesseract-ocr/tesseract), installed separately on Linux | Apache-2.0 |
| [reqwest](https://github.com/seanmonstar/reqwest), [Tokio](https://tokio.rs), [Serde](https://serde.rs) | MIT or Apache-2.0 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | MIT |

`Cargo.lock` and `package-lock.json` list every library with its exact version. A few small ones (cssparser, selectors, dtoa-short, option-ext) use MPL-2.0, unchanged. If you share a built copy of Jack, include the licence texts of all of them.
