# Contributing

Thanks for helping make CFOP Trainer better.

## Reporting bugs

Open an issue with:

- Your OS and terminal (e.g. Windows 11 + Windows Terminal)
- The app version (`cfop-trainer --version`)
- What you pressed / ran, what happened, and what you expected

## Developing

```bash
cargo test            # tests must pass
cargo build --release                 # terminal version
cargo build --release --features gui  # + desktop GUI
```

- Keep dependencies minimal. Terminal app: just `crossterm`. GUI is behind the `gui` feature (egui/eframe) so the terminal build stays tiny.
- New algorithm cases go in `src/algs.rs` with a unique `id` and a
  recognition tip. PLL/OLL algorithms must preserve F2L (there is a
  mental model in the cube simulator tests; double-check your alg on a
  real cube or simulator before submitting).
- Statistics follow WCA rules: ao5/ao12 drop best and worst, one DNF is
  dropped as worst, two DNFs make the average DNF.
- Bump `version` in `Cargo.toml` for a new pre-release; pushing to
  `main` rebuilds the binaries and refreshes that version's GitHub
  pre-release automatically.

## License

By contributing you agree your work is licensed under the MIT License.
