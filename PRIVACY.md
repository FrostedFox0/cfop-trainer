# Privacy Policy

_Last updated: 25 December 2026_

Short version: **CFOP Trainer collects nothing.** It has no account, no
analytics, no ads, no tracking and no telemetry, and the app itself makes
no network requests. Everything it saves stays on your own device unless
you choose to share it.

## What the app stores, and where

To make the timer and trainer useful, CFOP Trainer saves the following
**locally on your device only**, in plain-text TSV files:

- your solves: time, penalty (+2/DNF), scramble and the date/time of the solve;
- your algorithm-trainer progress: which cases you have practised, how
  you rated them, and your best drill times.

Default locations:

- Windows: `%APPDATA%\cfop-trainer\`
- macOS: `~/Library/Application Support/cfop-trainer/`
- Linux: `~/.local/share/cfop-trainer/`

You can change the location with the `CFOP_TRAINER_DATA` environment
variable. The app does not ask for or store your name, email address,
location, contacts, or any other personal information.

## What the app does not do

- No accounts or sign-in.
- No analytics, telemetry, crash reporting, advertising or tracking of
  any kind.
- No cookies (it is not a website).
- No network requests from the app itself. It works fully offline.
- No selling or sharing of data — there is no data to sell or share,
  because nothing leaves your device.

## Things you control

- **Export:** exporting solves to CSV only happens when you ask for it,
  and the file is written where you choose. What you then do with that
  file is up to you.
- **Clipboard:** pressing `c` on the scramble screen copies the scramble
  to your clipboard using your terminal's clipboard feature. Nothing else
  is copied.
- **Deleting your data:** delete `solves.tsv` and `trainer.tsv` in the
  data folder above (or delete the whole folder) and it is gone. There is
  no copy anywhere else to request deletion of.
- **Backups:** if you back up or sync the data folder yourself (for
  example with a cloud drive), that service's privacy policy applies to
  your backup.

## GitHub and downloads

The source code, releases and issue tracker are hosted on GitHub.
Visiting the repository, downloading a release, or opening an issue is
subject to GitHub's own privacy policy, and GitHub may collect information
such as your IP address and, if you are signed in, your account activity.
The project maintainers can see public information such as issue reports,
comments and download counts provided by GitHub, but they do not receive
your solves, statistics or any data from the app.

Please do not post personal information, passwords or other secrets in
public GitHub issues. Anything you post there is public.

## Building from source

If you build CFOP Trainer yourself, Cargo may download its dependencies
(currently `crossterm`) from crates.io. That is standard Rust tooling
behaviour and is governed by crates.io's policies; the finished app still
makes no network requests.

## Children

CFOP Trainer does not knowingly collect personal information from anyone,
including children, because it does not collect personal information at
all. As with any GitHub use, younger users should follow GitHub's terms
and their parent or guardian's guidance.

## Changes to this policy

If a future version ever changes what data is stored or adds any network
feature, this policy will be updated first and the change will be called
out in the release notes. The "last updated" date above shows the current
version.

## Contact

Privacy questions can be raised through the project's GitHub issue
tracker: <https://github.com/FrostedFox0/cfop-trainer/issues>
