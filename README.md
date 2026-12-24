<p align="right"><b>English</b> · <a href="README.vi.md">Tiếng Việt</a></p>

<h1 align="center"><img src="assets/glosslens.png" alt="GlossLens logo" width="88"><br>GlossLens</h1>
<p align="center"><b>Foreign audio on your PC. Vietnamese subtitles and voice, seconds later.</b></p>
<p align="center"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue"> <img alt="Platform: Windows 11" src="https://img.shields.io/badge/platform-Windows%2011-0078D4"> <img alt="Runs locally" src="https://img.shields.io/badge/runs-100%25%20locally-2ea44f"> <img alt="Interface in 11 languages" src="https://img.shields.io/badge/interface-11%20languages-8250df"></p>
<p align="center"><img src="docs/hero.gif" width="860" alt="An English narrator talks over a film; Vietnamese subtitles appear on a clear glass card at the bottom of the screen"></p>
<p align="center"><a href="#quick-start"><b>Install with one command</b></a> · <a href="#see-it-in-motion"><b>Watch the 22-second demo</b></a> · <a href="#build-from-source"><b>Build from source</b></a></p>

> **For Vietnamese speakers who watch foreign videos, streams and meetings.** GlossLens listens to the sound your PC plays, so it works with any app, even when there are no subtitles to turn on.

<details><summary>Also useful if you</summary>

- **read foreign articles:** put the glass over a page and the Vietnamese replaces the original text where it stood.
- **talk with foreigners:** speak Vietnamese into a microphone and the app says it in the other language.
- **are busy with your hands:** let one of 12 Vietnamese voices read, while the original sound steps back.
</details>

## Why GlossLens

| | GlossLens | [Windows Live Captions](https://support.microsoft.com/accessibility/windows/use-live-captions-to-better-understand-audio) | [LiveCaptions Translator](https://github.com/SakiRinn/LiveCaptions-Translator) |
|---|---|---|---|
| Translates into Vietnamese | Yes | No, only English and Simplified Chinese | Depends on the translation service you pick |
| Reads the translation aloud | Yes, one voice per speaker | Not listed | Not listed |
| Lowers the original sound while reading | Yes | Not listed | Not listed |
| Translates text on the screen | Yes | Not listed | Not listed |
| Where it translates | On your PC | On your PC | Online services, or a model you host yourself |
| What it needs | NVIDIA graphics card, about 14 GB of downloads | A Copilot+ PC for translation | Any PC with Windows Live Captions; much lighter |

<sub>From each product's own pages, checked in December 2026. "Not listed" means the page linked above does not mention it.</sub>

### Before and after

| Before | After |
|---|---|
| <img src="docs/nghe-truoc.png" alt="A film with an English narrator and no subtitles"> | <img src="docs/nghe-sau.png" alt="The same film with two lines of Vietnamese subtitles on clear glass"> |
| <img src="docs/doc-truoc.png" alt="An English article about electric cars under the glass, in its original text"> | <img src="docs/doc-sau.png" alt="The same article in Vietnamese in the same places, with figures and names in bold colour"> |

## See it in motion

<p align="center"><img src="docs/demo.en.gif" width="860" alt="Demo film: Vietnamese subtitles over a film, a Vietnamese voice while the original gets quieter, a knob that turns the background from dark to light, and a Vietnamese sentence answered in English"></p>

<table>
<tr><td width="50%"><img src="docs/giong-doc.en.png" alt="Two sound meters: the original gets quiet while the Vietnamese voice reads"></td><td><b>Listen instead of looking.</b> Twelve Vietnamese voices from the North, Centre and South. When two or three people talk, each one gets a voice of their own, a man's or a woman's to match, and keeps it. Other apps get quieter while it reads and come back afterwards.</td></tr>
<tr><td><img src="docs/dang-doc.gif" alt="An English article turning into Vietnamese, then shown with several ways to emphasise words"></td><td><b>Read a page in place.</b> Titles, paragraphs and tables keep their position. Nine ways to emphasise figures, names and key ideas, one click each. Live subtitles have seven of them.</td></tr>
<tr><td><img src="docs/micro.en.png" alt="A Vietnamese sentence spoken into the microphone and its English translation on the glass"></td><td><b>Talk both ways.</b> They speak English, you see Vietnamese. You speak Vietnamese, the app says it in English.</td></tr>
<tr><td><img src="docs/tuy-chon.en.png" alt="The options panel with three knobs for voice, original sound and background, and a choice of fonts"></td><td><b>Make it yours.</b> Six colours, six fonts, and one knob from solid dark through clear glass to solid light. The interface comes in 11 languages.</td></tr>
</table>

<sub>All pictures are drawn by the app itself over made-up scenery and a made-up article. Waiting times in the films are shortened.</sub>

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/arch-dark.en.svg">
  <img alt="Diagram: PC sound or a microphone goes to Whisper turbo and Nemotron 3, text under the glass goes to Windows OCR; Gemma 4 12B translates; the result is shown on the glass overlay and read by VieNeu-TTS v3" src="docs/arch-light.en.svg">
</picture>

## Measured speed

**Computer:** RTX 5060 Ti 16 GB, Core i5-14400F, 32 GB of memory, Windows 11, driver 595.79. **Test:** one 49-second English conversation between three computer-made voices who never pause, played once through the real app. **The delay has not been measured with real human speech yet.** Giving each person a voice has been tested with real people: 12 conversations put together from LibriSpeech recordings, one to three speakers, 206 clauses, one run; no clause got a voice of the wrong gender and nobody's voice changed.

| Mean wait after something is said | Whole sentences | Clause by clause (now) |
|---|---|---|
| Vietnamese text | 5.4 s | **2.6 s** |
| Vietnamese voice | 6.4 s | **3.9 s** |
| Left unread because it came too late | 5 of 11 sentences | **1 of 22 clauses** |

Reading mode, sample article with 15 blocks: the title after 0.3 s, the full page after 5.2 s, once the model is loaded. Loading takes about 7 s the first time.

Method, more figures and the commands to repeat them (in Vietnamese): [m0/KET-QUA-TOC-DO.md](m0/KET-QUA-TOC-DO.md), [m0/SO-SANH-MODEL.md](m0/SO-SANH-MODEL.md).

## System requirements

| Computer | Status | Translator |
|---|---|---|
| Windows 11, NVIDIA card with 11 GB of memory or more | Works; developed on 16 GB | Gemma 4 12B |
| Windows 11, NVIDIA card under 11 GB | Chosen automatically; not tried on a real card of this size | Index-Translate 2B |
| Mac with an Apple chip, macOS 14 or later | In testing, no installer offered yet | Gemma 4 E4B |
| No NVIDIA card | Not supported | |

You also need 22 GB of free disk space during setup, about 15 GB afterwards.

## Quick start

1. Open PowerShell in the folder where the app should live.
2. Run:

   ```powershell
   git clone https://github.com/shin-valterra-frontend/GlossLens.git; .\GlossLens\install.cmd
   ```

3. Open **GlossLens** on the desktop and press **Bật dịch** (Start).

The installer speaks Vietnamese; answer `y` to go on. The interface starts in Vietnamese too: open **Tùy chọn**, then **Ngôn ngữ**, to switch to English.

What it downloads, all into the cloned folder, without touching any Python or Ollama you already have:

| Part | Size | Source |
|---|---|---|
| Python and libraries | about 0.6 GB | NuGet, PyPI |
| NVIDIA libraries | 1.2 GB | PyPI |
| Speech and voice models | 2.4 GB | Hugging Face |
| Ollama | 1.8 GB | GitHub |
| Translator | 8 GB; a much smaller one is picked for cards under 11 GB | Ollama, Hugging Face |

If it is interrupted, run `install.cmd` again: finished parts are kept. Your Windows folder stays clean; to uninstall, delete the `GlossLens` folder and the desktop shortcut. Ollama also leaves a small pair of keys in `.ollama` in your user folder.

### First run and common problems

| You see | What to do |
|---|---|
| The first start takes a while | The models are loading. Later starts are shorter. |
| "Không thấy card NVIDIA" during setup | No NVIDIA card or driver was found. Update the driver, then run `install.cmd` again. |
| Subtitles, but some sentences are not read aloud | The speaker is faster than the voice. Late ones are only shown, so that the delay does not pile up. |
| Your screenshot does not show the glass | On purpose: the glass reads the picture behind it, so it hides itself from screenshots and screen sharing. |

### Shortcuts

| Keys | Action |
|---|---|
| `Ctrl+Alt+D` | Translation on or off |
| `Ctrl+Alt+R` | Listening or reading |
| `Ctrl+Alt+S` | PC sound or microphone |
| `Ctrl+Alt+1` / `2` / `3` | Subtitles only / with voice / original sound off |

Drag the card to move it, drag an edge to resize it, and use the mouse wheel on a knob for small steps.

## Privacy, offline use and telemetry

- **Nothing you hear or read leaves your PC.** The app does not record sound and does not write what was said to its log.
- **No telemetry, no account.** The app's own code opens connections only to the translator on your computer, `127.0.0.1:11539`.
- **Internet is needed only for setup.** Afterwards the models load from your disk in offline mode. We have not yet run a full test with the network unplugged. To check for yourself, disconnect after installing and use the app, or watch `glosslens.exe` in Windows Resource Monitor.

## Known limitations

- Tested mostly with English. Japanese, Chinese and Korean work, but their accuracy has not been measured.
- **Reading mode has not been verified on real websites yet**, only on sample English pages made for testing. Scrolling a real page is the least tested part. Other languages need the matching Windows OCR language pack.
- Men and women are told apart by pitch and timbre. Someone whose voice lies in between may get the wrong one for the first sentence. When many people talk over each other, one may be taken for another.
- Protected (DRM) video and several screens have not been tested.
- To answer in Japanese, Chinese or Korean, the matching Windows voice must be installed.
- Translations and transcripts can be wrong. Do not rely on them for medical, legal or safety decisions.

## Ethics and consent

- **The voices are synthetic.** They are the presets that ship with VieNeu-TTS. [Its authors state](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) that the speakers agreed to this use. GlossLens does not clone voices.
- **Other people's conversations:** tell the people in a meeting that you are using live translation, and follow the law where you are.
- Do not use the voices to pretend to be a real person. The audio carries no watermark added by GlossLens, so say that it is computer-made if you share it.

## License and model attribution

The source code is under the [MIT license](LICENSE). Parts downloaded during setup keep their own:

| Part | License | Commercial use |
|---|---|---|
| [faster-whisper-large-v3-turbo-ct2](https://huggingface.co/deepdml/faster-whisper-large-v3-turbo-ct2) | MIT | Yes |
| [Gemma 4 12B](https://ollama.com/library/gemma4) | Apache 2.0 | Yes |
| [Index-Translate 2B](https://huggingface.co/IndexTeam/Index-Translate-2B-GGUF) | Apache 2.0 | Yes |
| [Nemotron 3 Diarization](https://huggingface.co/nvidia/Nemotron-3-Diarization) | OpenMDW 1.1 | Read its license |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) © Pham Nguyen Ngoc Bao | Apache 2.0 | Yes |
| [MOSS-Audio-Tokenizer-Nano](https://huggingface.co/OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano-ONNX) | Apache 2.0 | Yes |
| [Ollama](https://github.com/ollama/ollama) | MIT | Yes |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [pywhispercpp](https://github.com/absadiki/pywhispercpp) (Mac) | MIT | Yes |
| [Piper](https://github.com/OHF-Voice/piper1-gpl) (`piper-tts`) and espeak-ng data | GPL-3.0-or-later | Read its license. It runs as a separate worker process (`workers/piper_worker.py`), not linked into the MIT app |
| Piper voices in `data/voices` (see `voice_registry.json`) | CC0 or CC BY, per voice | Read each model card. Voices with other licences (NC, AGPL, unknown) are disabled by default |
| cuBLAS, cuDNN | NVIDIA | Read its license |
| Be Vietnam Pro, Montserrat, Barlow, Playfair Display, Cormorant Garamond | SIL OFL 1.1 | Yes |

This table is a summary, not legal advice. The button design follows [Liquid Glass Button](https://liquidglassdesign.com/blog/liquid-glass-button).

## FAQ

**Is it free?** Yes, with no account and no paid plan.

**Can it translate into languages other than Vietnamese?** Not yet. The 11 languages are for buttons and messages.

**Can I teach it my own terms?** Yes. Add lines to `terminology/*.tsv`: the term, a tab, the translation.

**Does it work with Zoom, YouTube and games?** It hears whatever the PC plays, so it does not depend on the app. DRM video has not been tested.

**Will it run on AMD, Intel or no graphics card?** No. Speech recognition needs an NVIDIA card on Windows.

## Build from source

Install [Rust](https://rustup.rs), then:

```powershell
cargo test
cargo build --release
copy target\release\glosslens.exe bin\
```

`crates/` holds the Rust app, `workers/` the Python processes that listen, translate and speak, `m0/` the tests and measuring tools. The full specification is in Vietnamese: [DAC-TA.md](DAC-TA.md).

## Contribute

Reports from other computers and native speakers' corrections of the interface texts help most. Start with [CONTRIBUTING.md](CONTRIBUTING.md), [open an issue](https://github.com/shin-valterra-frontend/GlossLens/issues/new/choose), or see the [changelog](CHANGELOG.md).

**Next:** the Mac version, the delay with real human speech, and measured accuracy for Japanese, Chinese and Korean.

If GlossLens helps you, a star helps other people find it.
