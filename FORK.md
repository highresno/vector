# Magnus's Vector

This is a personal version of VectorCraft, called **Vector**, used by one person (Magnus). It
follows the original at its own pace; see `UPSTREAM.md`. Its sibling is Magnus's Photo
(`highresno/photocraft`), which uses the same update system and rules.

## Rules for AI agents here

`AGENTS.md` is upstream's file and describes how the code is organised; keep it unchanged so
syncs merge cleanly. Its process rules (claims, upstream issues, CI, pull request etiquette) are
for the storytold project, not for this repository. Here:

- Magnus is the operator and decides. Iterate fast; small direct commits are fine.
- AI work always goes to `experimental` (direct commits or pull requests against it). Never push
  to `main` unless Magnus asks; see "Merging to Stable" below.
- Commit messages are Magnus's release notes: the update popover shows each commit's first line.
  Write it as one short plain-English sentence about what he will notice in the app ("Ctrl +
  right-drag changes brush hardness"), not about code ("hr_update: refactor poll"). Split work so
  each commit is one noticeable change; put technical detail in the commit body.
- Keep `experimental` linear: rebase on `origin/experimental` before pushing (`git pull
  --rebase`), never merge it into your branch, so no merge commits reach the history. (The
  popover hides merge commits and `[skip ci]`-style tags anyway.)
- Keep small changes out of `crates/engine` when you can (store a fork-only setting on the UI
  side): a change there makes Magnus's PC recompile the engine and ~40 crates after it, which
  takes many minutes, while a change in `crates/ui-egui` alone rebuilds one crate and the app.
- Never build the whole app in the cloud. At most a quick check of what changed (`cargo check -p
  <crate>`), then push to `experimental`; Magnus's PC builds it through the update button.
- Never run failure or crash tests in Magnus's real app folder (`%LOCALAPPDATA%\VectorCraftHR`) or
  on his branches: use a scratch folder and a scratch branch (see the test hooks below).
- Do not open issues or pull requests on `storytold/*` unless Magnus asks.
- GitHub Actions are switched off for this repository (repository settings). Builds happen on
  Magnus's own computer. Upstream's workflow files stay in `.github/` so syncs merge cleanly.
- Our changes should live in as few, clearly marked places as possible (`// fork:` comments), so
  upstream syncs stay easy.
- Every feature or change Magnus asks for gets an entry under "Local changes" in `UPSTREAM.md`
  (what, why, files, what to do on sync), in the same commit. Every sync with upstream is logged
  there too.

## Running from source (fastest way to see a change)

On Windows (PowerShell), from the repository folder:

```powershell
.\scripts\fork\dev.ps1
```

It runs `cargo run -p vectorcraft -- --new-instance` with its own settings folder, so it never
touches the installed app.

## Updates: the round button (Stable and Experimental)

Magnus's standard update system. The round button at the right end of the title bar (after the
workspace switcher; VectorCraft has no theme toggle there) opens the Updates popover. Two channels:

- **Stable** follows `main`. **Experimental** follows `experimental`, where all AI work lands.
- Experimental checks every 15 seconds (`git ls-remote`, no API quota), Stable at start and every
  6 hours. A new change shows a dot on the button and a toast.
- **Update and restart** builds on this PC: fetch the branch into the update checkout, build
  only what changed (`cargo build --profile hr`, incremental), run the new build's `--version`,
  stage it, close the app, and the launcher swaps the build in and starts it. Tens of seconds
  for a small change; the first build after a big upstream sync takes minutes.
- Crash on launch: the new build must write its health marker within 30 seconds; if not, the
  launcher puts the previous build back, starts it, and flags the commit. The app reports it as a
  GitHub issue in `highresno/vector` (with the log, through `gh`), where the AI reads it. A failed
  build is reported the same way, and the app stays on the build it has.
- Each channel has its own settings: Stable uses `%APPDATA%\VectorCraft` (the normal place),
  Experimental `%LOCALAPPDATA%\VectorCraftHR\data\experimental` (through `VECTORCRAFT_CONFIG_DIR`),
  copied from Stable at its first start. Experimental never writes to Stable's settings.
- Help > Check for Updates opens the popover. The original VectorCraft updater (GitHub releases,
  `craft::update`) is switched off.

Code: `crates/ui-egui/src/hr_update/` (engine and popover), `apps/vectorcraft-hr` (launcher and
swap helper), `[profile.hr]` in `Cargo.toml`, and the `// fork:` lines that plug them in
(`lib.rs`, `app.rs`, `chrome.rs`, `dialogs/host.rs`, `updates_ui.rs`).

### Layout on Magnus's PC

`%LOCALAPPDATA%\VectorCraftHR`: `src\` (the checkout the button builds; never edit it),
`target\` (build cache), `app\current\`, `app\previous\`, `vectorcraft-hr.exe` (the Start
menu and desktop shortcut "Vector" points here), `state.json`, `health\`, `logs\`.

One-time setup, or to refresh the launcher after it changed (PowerShell):

```powershell
irm https://raw.githubusercontent.com/highresno/vector/experimental/scripts/fork/setup.ps1 | iex
```

Test hooks: `VECTORCRAFT_HR_EXPERIMENTAL_BRANCH` / `VECTORCRAFT_HR_STABLE_BRANCH` point a channel
at another branch, for end-to-end tests on a scratch branch.

### Merging to Stable (only when Magnus asks)

Tag the old `main` as `stable-YYYYMMDD-HHMM`, merge `experimental` into `main`, check that `main`
builds, push both, and tell Magnus the tag. The tag is for rolling back on request.
