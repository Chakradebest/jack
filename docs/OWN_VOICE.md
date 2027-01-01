# Your own voice

Jack can speak like a short recording. Everything stays on your PC: the recording is never uploaded, and it isn't part of this project. Use only a computer-made voice, your own, or that of someone who said yes.

1. Download [sherpa-onnx-pocket-tts-int8-2026-01-26.tar.bz2](https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/sherpa-onnx-pocket-tts-int8-2026-01-26.tar.bz2), 98 MB, and unpack it into `models/voice` beside Jack. Its SHA-256 is `f4da7c7bd465f7b91e89191487fe90504396a51d6f0bcf94d0787633e2657293`.
2. Put the recording beside it as `models/voice/my-voice.wav`.
3. In Jack's settings, choose Voice on this PC: Your own voice.

## A recording that sounds clear

It decides nearly everything. Three to six seconds are enough. It should begin right at the start of a sentence, end with one, and have no music or echo. With one and the same voice, 15% of the words came out wrong when the recording began badly, and about 3% with another part of it.

To measure yours: `JACK_SOUNDS=some/folder cargo test own_voice_is_clear -- --ignored --nocapture` in `src-tauri`. Jack's own speech reader then writes down what it understands.
