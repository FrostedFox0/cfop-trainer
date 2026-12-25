## CFOP Trainer v0.1.0-alpha.1 (pre-release)

First public build of CFOP Trainer — a fast, open-source, multi-purpose
speedcubing trainer written in Rust. One tiny binary, no account, works
offline, saves everything on your own machine.

### What's in it

- **Timer** — 20-move scrambles with coloured cube-net preview, optional
  15s WCA inspection (automatic +2 after 15s, DNF after 17s),
  hold-SPACE-and-release start, +2 / DNF / undo, PB celebrations.
- **Algorithm trainer** — 2-look OLL (10 cases), full PLL (21) and F2L
  triggers (8) with recognition tips, spaced-repetition ratings
  (1 again / 2 hard / 3 good / 4 easy) and an execution drill timer.
- **Stats & history** — PB, mean, current/best ao5 and ao12 with proper
  WCA trimming and DNF rules, full history, CSV export.
- **Scramble generator** with cube preview and copy-to-clipboard.
- **CLI** — `scramble`, `algs`, `stats`, `export`, `add`, `--help`.

### How to use

1. Download the file for your system below and unzip it:
   - Windows: `cfop-trainer-v0.1.0-alpha.1-windows-x86_64.zip`
   - macOS (Apple Silicon): `cfop-trainer-v0.1.0-alpha.1-macos-arm64.tar.gz`
   - Linux: `cfop-trainer-v0.1.0-alpha.1-linux-x86_64.tar.gz`
2. Run `cfop-trainer` (Windows: `cfop-trainer.exe`). A terminal menu opens.
   Move with ↑/↓, **Enter** opens, **Esc** goes back, `q` quits.
3. **Timer:** scramble your cube, **hold SPACE** until green, release to
   start, press SPACE to stop. Solves save automatically. After a solve:
   Enter = next, **2** = +2, **d** = DNF, **u** = undo. Press **i** for
   15s inspection, **n** for a new scramble.
4. **Algorithm trainer:** recall the algorithm, SPACE reveals it, rate
   yourself 1–4. Press **t** to drill execution speed.
5. **Stats:** PB, ao5/ao12 and history; **e** exports CSV.

Data is saved automatically (Windows `%APPDATA%\cfop-trainer\`, macOS
`~/Library/Application Support/cfop-trainer/`, Linux
`~/.local/share/cfop-trainer/`). Set `CFOP_TRAINER_DATA` to move it.

### Possible errors and fixes

- **Windows SmartScreen ("Windows protected your PC")** — the binary
  isn't code-signed yet. Click **More info → Run anyway**. Verify the
  SHA-256 against `SHA256SUMS.txt` if you want to be certain.
- **Window opens and closes instantly** — unzip first, then run it from
  Windows Terminal (`.\cfop-trainer.exe`) so messages stay visible.
- **macOS "developer cannot be verified"** — right-click → **Open** →
  **Open**. If it says "damaged":
  `xattr -d com.apple.quarantine ./cfop-trainer`
- **Linux/macOS "Permission denied"** — `chmod +x cfop-trainer` first.
- **"Terminal too small"** — resize to at least 64 × 20. Bigger windows
  also show the cube-net preview on the timer screen.
- **Holding SPACE doesn't start** — some terminals don't report key
  releases: press SPACE, wait for green, press SPACE again. Windows
  Terminal gives proper hold-and-release.
- **No colours / boxes instead of blocks** — use a modern terminal
  (Windows Terminal, Terminal.app/iTerm2, current Linux terminal).
  Everything still works without colour.
- **Antivirus false positive** — download only from this repo, check the
  checksum, or build from source with `cargo build --release`.
- **Solves not saving** — run `cfop-trainer stats` to see the data
  folder and check it's writable, or set `CFOP_TRAINER_DATA`.
- **Corrupt data file** — the app skips bad lines instead of crashing;
  rename `solves.tsv`/`trainer.tsv` to start fresh.

### Known limitations

Random-move scrambles (not WCA random-state yet), unsigned binaries,
terminal UI only. Bug reports very welcome — include your OS, terminal
and what you pressed.

MIT licensed. Source, full docs and roadmap in the README.
Please also see the [Terms and Conditions](https://github.com/FrostedFox0/cfop-trainer/blob/main/TERMS.md)
and [Privacy Policy](https://github.com/FrostedFox0/cfop-trainer/blob/main/PRIVACY.md)
— short version: pre-release practice tool, and the app collects nothing;
your solves stay on your device.
