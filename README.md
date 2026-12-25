# CFOP Trainer

A fast, open-source, multi-purpose speedcubing trainer written in Rust.
One tiny binary (under 1 MB, starts instantly, no account, no internet
needed) that does the jobs you normally need three websites for:

- **Timer** — 20-move scrambles with a coloured cube-net preview, optional
  15-second WCA inspection (with automatic +2 / DNF), hold-space-to-start
  like a Stackmat, +2 / DNF / undo after every solve, PB celebrations.
- **Algorithm trainer** — 2-look OLL (10 cases), full PLL (all 21) and
  F2L triggers, each with a recognition tip. Recall it, reveal it, rate
  yourself 1–4; cases you find hard come back more often (spaced
  repetition). Includes an execution drill timer with per-case bests.
- **Stats & history** — PB single, mean, current/best ao5 and ao12
  (proper WCA trimming, DNF rules included), full solve history, CSV export.
- **Scramble generator** — fresh scrambles with cube preview, copy to clipboard.
- **CLI mode** — `scramble`, `algs`, `stats`, `export`, `add` for scripting.

Your solves are saved automatically on your own machine. Nothing is uploaded.

> **Pre-release:** `v0.1.0-alpha.1` is the first public build. It works and
> is tested, but expect rough edges and please report bugs as issues.

## How to use

### 1. Download

Grab the file for your system from the
[latest pre-release](https://github.com/FrostedFox0/cfop-trainer/releases):

| System | File |
| --- | --- |
| Windows | `cfop-trainer-v0.1.0-alpha.1-windows-x86_64.zip` |
| macOS (Apple Silicon) | `cfop-trainer-v0.1.0-alpha.1-macos-arm64.tar.gz` |
| Linux | `cfop-trainer-v0.1.0-alpha.1-linux-x86_64.tar.gz` |

Unzip it, then run the `cfop-trainer` program inside. It is a terminal
app, so a terminal window opens with the menu:

```text
                 ■  CFOP TRAINER
          v0.1.0-alpha.1 · timer · algorithms · stats

  ▶ 1. Timer
       Scramble, inspection, hold-space timer, +2 / DNF, PBs and averages
    2. Algorithm Trainer
       2-look OLL, full PLL and F2L triggers with spaced repetition
    3. Stats & History
       PB, ao5, ao12, every solve, CSV export
    4. Scramble Generator
       Fresh scrambles with a coloured cube preview
    5. Help / How to Use
       Controls, tips and fixes for common problems
    6. Quit
```

Move with **↑/↓** (or `j`/`k`), press **Enter** to open, **Esc** to go
back, `q` to quit. Number keys jump straight to a menu item.

### 2. Timing solves

1. Open **Timer**. Scramble your cube using the moves at the top
   (the coloured net shows what your cube should look like).
2. **Hold SPACE** until the timer turns green, then **release** to start.
3. Solve, then press **SPACE** (or any key) to stop. The solve saves itself.
4. After a solve: **Enter** = next scramble, **2** = +2 penalty,
   **d** = DNF, **u** = undo/delete that solve.
5. Want inspection? Press **i** to turn it on, then **Enter** starts the
   15-second countdown. Starting after 15s is an automatic +2, after 17s a DNF,
   just like a real WCA round. **n** gives a new scramble any time.

### 3. Training algorithms

1. Open **Algorithm Trainer** and pick 2-Look OLL, PLL, F2L Triggers or All.
2. You get a case name and a recognition tip, with the algorithm hidden.
   Say it (or do it on your cube) from memory, then press **SPACE** to reveal.
3. Rate yourself honestly: **1** again, **2** hard, **3** good, **4** easy.
   Hard cases return more often; easy ones fade away.
4. Press **t** to drill execution speed — the clock runs until you press
   SPACE, and your best drill per case is remembered. **n** skips a case.

### 4. Stats, export and the command line

**Stats & History** shows PB, mean, ao5/ao12 and every solve.
Press **e** there to export a CSV, **u** to delete your last solve.

From a terminal you can also run:

```bash
cfop-trainer scramble 5        # print 5 scrambles
cfop-trainer algs pll          # list PLLs (also: oll, f2l, all)
cfop-trainer stats             # PB, averages, recent solves
cfop-trainer export solves.csv # export history
cfop-trainer add 12.34         # add a solve manually (seconds)
cfop-trainer --help
```

### 5. Where your data lives

Solves and trainer progress are saved automatically as plain-text TSV
files (easy to back up or rescue by hand):

- Windows: `%APPDATA%\cfop-trainer\`
- macOS: `~/Library/Application Support/cfop-trainer/`
- Linux: `~/.local/share/cfop-trainer/`

Set the `CFOP_TRAINER_DATA` environment variable to use a different folder
(for example, a synced folder so your history follows you).

CFOP Trainer has no account, analytics or tracking and makes no network
requests — see the [Privacy Policy](PRIVACY.md) for details.

## Possible errors and fixes

**Windows: "Windows protected your PC" (SmartScreen)**
The binary isn't code-signed yet, so Windows is cautious. Click
**More info → Run anyway**. Only do this for downloads from this repo's
releases page, and check the SHA-256 in `SHA256SUMS.txt` if you want to be sure.

**Windows: it opens and closes instantly / nothing happens**
Run it from **Windows Terminal** instead of double-clicking, so you can see
any message: open the folder, right-click → *Open in Terminal*, then
`.\cfop-trainer.exe`. Also make sure you unzipped the download first —
running it from inside the zip preview can fail.

**macOS: "cannot be opened because the developer cannot be verified"**
Right-click the program → **Open** → **Open**. If macOS says it is
"damaged", clear the quarantine flag in Terminal:
`xattr -d com.apple.quarantine ./cfop-trainer`

**Linux/macOS: "Permission denied"**
Make it executable: `chmod +x cfop-trainer`, then `./cfop-trainer`.

**"Terminal too small"**
Resize the window to at least 64 × 20 characters. A bigger window also
shows the coloured cube-net preview on the timer screen.

**Holding SPACE doesn't start the timer**
Some terminals don't report key releases. Fix: press SPACE, wait for
green, then **press SPACE again** to start. Using Windows Terminal
(Windows) or a modern terminal (macOS/Linux) gives proper hold-and-release.

**No colours, or blocks show as boxes/question marks**
Your terminal or font lacks colour/block support. Use Windows Terminal,
Terminal.app/iTerm2, or a current Linux terminal, and a font with block
characters (most default monospace fonts are fine). Everything still
works without colour — the timer logic is unaffected.

**Antivirus flags the download**
Unsigned small Rust binaries occasionally get false positives. Download
only from this repo, verify the SHA-256 checksum from the release, and
build from source (below) if you'd rather trust your own compiler.

**My solves aren't saving**
Check you can write to the data folder listed above (run
`cfop-trainer stats` — it prints the folder). If that folder is locked
down, point `CFOP_TRAINER_DATA` somewhere writable. Saves are
write-then-rename, so a crash mid-save won't corrupt your history.

**A data file got corrupted / I edited it wrong**
The app skips lines it can't parse instead of crashing. To start fresh,
rename `solves.tsv` / `trainer.tsv` in the data folder (keep the old
file as a backup) and reopen the app.

**Building from source fails**
You need Rust 1.74 or newer (`rustup update`). On Linux you also need a
C linker (`sudo apt install build-essential` on Debian/Ubuntu). Then
`cargo build --release` and the binary is in `target/release/`.

**Scrambles feel different from WCA scrambles**
Known alpha limitation: scrambles are random-move (20 moves, no repeated
faces/axes), not WCA random-state. They're great for practice; official
competition scrambles come from TNoodle. Random-state generation is on
the roadmap.

## Build from source

```bash
git clone https://github.com/FrostedFox0/cfop-trainer.git
cd cfop-trainer
cargo test            # run the test suite
cargo build --release # binary in target/release/
```

## Roadmap

- Random-state (WCA-style) scrambles
- Cross / X-cross trainer
- Full OLL (57) and one-handed / big-cube scrambles
- Session support and graphs
- Signed Windows/macOS binaries

## Contributing

Issues and pull requests are welcome — bug reports with your OS, terminal
and what you pressed are gold. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Terms, privacy and license

- [Terms and Conditions](TERMS.md) — pre-release status, fair-play use,
  no warranty, and the rules for modified versions.
- [Privacy Policy](PRIVACY.md) — short version: the app collects nothing
  and everything stays on your device.
- [MIT License](LICENSE) — free to use, copy, modify and share.
