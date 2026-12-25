# Changelog

## Unreleased

- Added [Terms and Conditions](TERMS.md) and [Privacy Policy](PRIVACY.md),
  linked from the README and release notes.

## v0.1.0-alpha.1 — first pre-release

- Interactive terminal UI with menu, timer, algorithm trainer, stats,
  scramble generator and built-in help.
- Timer: 20-move scrambles with coloured cube-net preview, optional
  15s WCA inspection with automatic +2/DNF, hold-space start,
  +2 / DNF / undo, PB and ao5/ao12 tracking.
- Algorithm trainer: 2-look OLL (10), full PLL (21), F2L triggers (8),
  recognition tips, spaced repetition ratings, execution drill timer.
- Stats: PB, mean, current/best ao5 and ao12 with WCA trimming and DNF
  rules, full history, CSV export.
- CLI: `scramble`, `algs`, `stats`, `export`, `add`, `--help`, `--version`.
- Automatic local saving (plain-text TSV, crash-safe writes).
- Pre-built binaries for Windows, macOS (Apple Silicon) and Linux via
  GitHub Actions, with SHA-256 checksums.

Known limitations: random-move scrambles (not WCA random-state),
unsigned binaries (SmartScreen/Gatekeeper warnings), terminal UI only.
