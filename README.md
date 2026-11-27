# LyricToolsNotepad

A free, open-source lyric notepad for Windows and iPhone, built for rap and songwriting:
live syllable counts on every line, rhymes for any word you highlight, and
titled sections you can fold away while you work on the next verse.

![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20iOS-blue)
![License](https://img.shields.io/badge/license-MIT-lightgrey)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange)

## Download

Grab the latest from the **Releases** page:

- **`LyricToolsNotepad-<version>-setup.exe`**: the installer. Per-user, no admin
  rights needed. Adds a Start Menu shortcut and (optional) a right-click
  **Open with LyricToolsNotepad** entry for `.txt` files.
- **`LyricToolsNotepad-<version>-portable-win64.zip`**: unzip and run
  `LyricToolsNotepad.exe`; settings stay in that folder. The installer is
  inside the zip too, so this one download covers both.

The app isn't code-signed yet, so Windows SmartScreen may warn on first run:
click **More info → Run anyway**.

**iPhone:** see [docs/IOS.md](docs/IOS.md) — install from a Windows PC with
Sideloadly (free Apple ID), and sync lyrics with your PC through iCloud Drive.

## What it does

- **Syllable counts**: each line's count sits in the left gutter, color-coded
  so lines that should scan the same visibly match. Knows rap spelling:
  `droppin'`, `finna`, `y'all`, `bitch'll`, and more.
- **Highlight-to-rhyme**: double-click a word for a dropdown of rhymes
  (Perfect, Near, or Near + Perfect). ↑/↓ and Enter, or click, to swap the
  word in. Esc or click away to close. Works offline.
- **Synonyms & Deep Search** (F7 / F8): online lookups via the free
  [Datamuse API](https://www.datamuse.com/api/) for when you want more options.
- **Spell check made for lyrics**: typos get a red wavy underline, but slang,
  dropped g's (`droppin'`), contractions and ad-libs don't. Right-click for
  fixes or **Add to dictionary**; double-click shows **Did you mean** above
  the rhymes; F9 jumps to the next mistake.
- **Home page**: every lyric in your lyrics folder as a card (title,
  sections, first lines, last edited), with search.
- **Sections you can fold**: `[Verse 1]`, `[Chorus]`… get a fold arrow;
  collapse what you're not working on.
- **Formatting**: bold, italic, underline and headings, stored as plain-text
  markers so your files still open anywhere:

  | Looks like | Typed as | Shortcut |
  |---|---|---|
  | **bold** | `**bold**` | Ctrl+B |
  | *italic* | `*italic*` | Ctrl+I |
  | <u>underline</u> | `__underline__` | Ctrl+U |
  | Song title | `# Song title` | Ctrl+Shift+H |
  | Section | `[Chorus]` | Ctrl+Shift+N |

## Shortcuts

| | |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S | New lyric / Open / Save |
| Ctrl+1 / 2 / 3 | Perfect / Near / Near + Perfect rhymes |
| F6 | Rhymes for the word at the cursor |
| F7 / F8 | Synonyms / Deep Search (online) |
| F9 | Next spelling mistake |
| Ctrl+= / Ctrl+- / Ctrl+0, or Ctrl + mouse wheel | Text size |
| Ctrl+Shift+P | 📌 Pin the window on top of other apps (e.g. FL Studio) |

## Building from source

Needs [Rust](https://rustup.rs).

```
cargo run              # run it
cargo test             # tests
build_release.bat      # Windows: dist\ portable zip + installer (installer needs NSIS 3)
./package_from_linux.sh  # same, cross-compiled from Linux
```

## Releasing

1. Bump `version` in `Cargo.toml` (and add a `CHANGELOG.md` entry), commit, push.
2. On GitHub: **Releases → Draft a new release**, type the tag `v<version>`
   (e.g. `v1.0.1`, "create new tag on publish"), add notes, **Publish**.

GitHub Actions (`.github/workflows/release.yml`) then builds the installer and
the portable zip on Windows and attaches them to that release (~10 min).

## License & credits

MIT, see [`LICENSE`](LICENSE).
Bundled: the [CMU Pronouncing Dictionary](crates/lyrics-core/data/CMUDICT_LICENSE.txt), the
[SCOWL English word lists](crates/lyrics-core/data/WORDLIST_LICENSE.txt) and
[JetBrains Mono](assets/fonts/FONT_LICENSE.txt). Built with
[egui](https://github.com/emilk/egui). The original Notepad++ plugin (LyricTools++)
lives in [`legacy/notepadpp-plugin`](legacy/notepadpp-plugin).
