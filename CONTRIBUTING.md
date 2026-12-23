# Contributing · Góp sức

English or Vietnamese are both fine. Tiếng Việt hay tiếng Anh đều được.

## Report how it runs on your computer
Open a bug report with your graphics card and its memory, your Windows version, and what you expected. `data/app.log` helps. In normal use it does not contain what was said, but look through it before you post it.

## Change the code
1. Install [Rust](https://rustup.rs) and run `install.cmd` once, so that the models are there.
2. Make one change per pull request.
3. Run `cargo test`. For changes to buttons or knobs also run `python m0/test_clicks.py` with `KD_AWAY=1`, which keeps the test window off your screen.
4. Do not put names, email addresses, personal paths, recordings or copyrighted videos into the repository.

## Extend it
- **Terms:** add lines to a file in `terminology/`: the term, a tab, the translation, a tab, a note. A leading `_` in the file name switches the file off.
- **Interface language:** the texts are in `crates/app/src/i18n.rs`. Corrections by native speakers are very welcome; nobody has checked them yet.
- **Voice:** voices are listed in `runtime.toml`. Only voices whose owner agreed to the use can be accepted, and please say where they come from.

A new design for the interface needs a picture or a mock-up in an issue first.
