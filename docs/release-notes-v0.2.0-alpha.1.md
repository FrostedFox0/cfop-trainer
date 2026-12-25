## CFOP Trainer v0.2.0-alpha.1 (pre-release)

Now with a proper desktop GUI, alongside the terminal version. Same
Rust core, same saved solves — use whichever you like, your PBs and
trainer progress are shared between them.

### Screenshots

**GUI timer** — hold SPACE (or the big button), release to start:

![GUI timer](https://raw.githubusercontent.com/FrostedFox0/cfop-trainer/main/assets/gui-timer.png)

**GUI algorithm trainer** — recall it, reveal it, rate yourself:

![GUI algorithm trainer](https://raw.githubusercontent.com/FrostedFox0/cfop-trainer/main/assets/gui-trainer.png)

**Terminal version** — still tiny, still instant:

![Terminal timer](https://raw.githubusercontent.com/FrostedFox0/cfop-trainer/main/assets/tui-timer.png)

### What's new

- **Desktop GUI** (`cfop-trainer-gui`): Timer, Algorithm Trainer, Stats,
  Scrambles and Help tabs in a real window. Clickable hold-to-start
  button plus SPACE, coloured cube-net preview, inspection countdown,
  drill timer, CSV export.
- **Terms and Conditions + Privacy Policy** added to the repo and
  linked from the README and these notes.
- README is also attached below as its own release asset.
- Code tidy-up pass; no behaviour changes to timing or stats.

Everything from v0.1 is still here: 20-move scrambles, optional 15s WCA
inspection with automatic +2/DNF, 2-look OLL (10) + full PLL (21) + F2L
triggers with spaced repetition, PB/ao5/ao12 with WCA trimming, CLI
commands (`scramble`, `algs`, `stats`, `export`, `add`).

### How to use

1. Download the file for your system below and unzip it:
   - Windows: `cfop-trainer-v0.2.0-alpha.1-windows-x86_64.zip`
   - macOS (Apple Silicon): `cfop-trainer-v0.2.0-alpha.1-macos-arm64.tar.gz`
   - Linux: `cfop-trainer-v0.2.0-alpha.1-linux-x86_64.tar.gz`
2. Run **`cfop-trainer-gui`** for the window version, or
   **`cfop-trainer`** for the terminal version.
3. **Timer:** scramble your cube, **hold SPACE** (or hold the big button)
   until green, release to start, press SPACE to stop. Solves save
   automatically. +2 / DNF / undo buttons appear after a solve; tick
   **15s inspection** for the WCA countdown.
4. **Algorithm trainer:** recall the algorithm, reveal it, rate yourself
   1–4 (buttons or number keys). Hard cases come back more often.
5. **Stats:** PB, ao5/ao12, full history, CSV export.

Data is saved automatically (Windows `%APPDATA%\cfop-trainer\`, macOS
`~/Library/Application Support/cfop-trainer/`, Linux
`~/.local/share/cfop-trainer/`). Set `CFOP_TRAINER_DATA` to move it.

### Possible errors and fixes

- **Windows SmartScreen ("Windows protected your PC")** — the binaries
  aren't code-signed yet. Click **More info → Run anyway**. Verify the
  SHA-256 against `SHA256SUMS.txt` if you want to be certain.
- **Window opens and closes instantly** — unzip first, then run it from
  Windows Terminal (`.\cfop-trainer-gui.exe`) so any message stays visible.
- **macOS "developer cannot be verified"** — right-click → **Open** →
  **Open**. If it says "damaged":
  `xattr -d com.apple.quarantine ./cfop-trainer-gui`
- **Linux/macOS "Permission denied"** — `chmod +x cfop-trainer-gui` first.
- **Linux GUI won't start / missing library** (e.g. `libxkbcommon-x11`):
  install the usual desktop libraries, e.g. on Debian/Ubuntu:
  `sudo apt install libxkbcommon-x11-0 libgl1` — or just use the terminal
  version, which needs none of that.
- **SPACE does nothing in the GUI** — click inside the window first so it
  has keyboard focus.
- **"Terminal too small"** (terminal version) — resize to at least 64 × 20.
- **Holding SPACE doesn't start** (terminal version) — some terminals
  don't report key releases: press SPACE, wait for green, press SPACE again.
- **Antivirus false positive** — download only from this repo, check the
  checksum, or build from source with `cargo build --release --features gui`.
- **Solves not saving** — run `cfop-trainer stats` to see the data folder
  and check it's writable, or set `CFOP_TRAINER_DATA`.
- **Corrupt data file** — the app skips bad lines instead of crashing;
  rename `solves.tsv`/`trainer.tsv` to start fresh.

### Known limitations

Random-move scrambles (not WCA random-state yet), unsigned binaries.
Bug reports very welcome — include your OS and what you pressed.

MIT licensed. Please also see the
[Terms and Conditions](https://github.com/FrostedFox0/cfop-trainer/blob/main/TERMS.md)
and [Privacy Policy](https://github.com/FrostedFox0/cfop-trainer/blob/main/PRIVACY.md)
— short version: pre-release practice tool, and the app collects
nothing; your solves stay on your device.
