# Upstream sync log

This repository (`highresno/vector`) is Magnus's own version of VectorCraft, called **Vector**. It
is **not** a GitHub fork: it carries the full history of the original, and the original is a git
remote.

| | |
|---|---|
| Original (upstream) | https://github.com/storytold/vectorcraft |
| Remote name | `upstream` |
| Base release | **v0.25.2** (`b8e28a9f71e78638233896dab6fd709b423c83e5`, 2026-12-03) |
| Currently synced to | **v0.25.2** |

## Branches

- `main`: **Stable**, the version Magnus uses every day.
- `experimental`: **Experimental**, where all AI work lands first. Merged into `main` only when
  Magnus asks (FORK.md › Merging to Stable).
- `upstream-sync/<tag>`: a temporary branch for one sync (see below).

## How to sync with the original (procedure for an AI)

Upstream lands many commits a day, mostly from bots. **Sync by release tag, not by single PRs**,
unless Magnus asks for one specific upstream PR.

1. `git remote add upstream https://github.com/storytold/vectorcraft` (if missing), then
   `git fetch upstream --tags`.
2. Pick the target: the newest stable tag (`vX.Y.Z`, no `-rc`, no `-nightly`) newer than
   "Currently synced to", unless Magnus names another tag.
3. **Read "Local changes" below first.** For each entry, look at what upstream changed between
   "Currently synced to" and the target in that entry's files and area
   (`git diff <synced>..<tag> -- <paths>`, `git log --oneline <synced>..<tag> -- <paths>`).
4. `git switch -c upstream-sync/<tag> experimental` and `git merge <tag>`.
5. Resolve conflicts. Rules:
   - Every local change keeps doing what its **Why** says. Follow its **On sync** note.
   - **When upstream touched the same area as a local change** (conflict or not: e.g. upstream
     reworked the same feature, or now offers its own version of it), do not guess. Finish what
     is clear, then ask Magnus in plain Norwegian, one short question per case: what upstream
     changed, what his version does, and the options (keep mine / take theirs / combine), with
     your recommendation. Leave those spots on his version until he answers.
   - Everything else: take upstream's version.
6. Quick check only (`cargo check -p vectorcraft -p vectorcraft-hr`, plus the tests named in the
   local changes you touched). Never build the whole app in the cloud: Magnus's PC builds it.
7. Append an entry to the log below: tag, commit, date, what was taken, what was skipped or
   kept local and why, conflicts and how they were resolved, what Magnus decided. Update
   "Currently synced to".
8. Push the sync branch merged into `experimental` (Magnus gets it through the update button).
   Into `main` only when he says so.

To take a single upstream PR instead: `git cherry-pick -m 1 <merge-commit>` (or the PR's commits)
onto `experimental`, and log it as "cherry-pick" with the PR number.

## Local changes

Everything Magnus has that the original does not, so a sync can tell **his choices** from
**upstream's defaults**. Whoever adds or changes a local feature adds or updates its entry here in
the same commit. Format:

```
### <short name> (since <date>)
- What: what it does, in a sentence or two.
- Why: what Magnus wants from it (the intent to protect).
- Files: paths, and "// fork:" lines.
- On sync: what to do when upstream changes this area.
```

### Fork tooling and rules (since 2026-12-04)
- What: `FORK.md` (rules for AI here), this file, `CLAUDE.md`, `scripts/fork/dev.ps1`.
- Why: so any AI knows this is Magnus's version, works on `experimental`, and syncs safely.
- Files: as listed. Upstream has a `CLAUDE.md` that only says `@AGENTS.md`.
- On sync: keep ours (it includes both FORK.md and AGENTS.md). Never edit upstream's `AGENTS.md`.

### Own update system (since 2026-12-04)
- What: the round update button at the right end of the title bar with the Updates popover;
  Stable (`main`) and Experimental (`experimental`) channels; Experimental checks every 15 s;
  updates build only what changed on Magnus's PC and restart; a build that crashes on launch is
  rolled back; each channel has its own settings folder; a folded "Update history" in the popover
  lists every installed update with its commit messages. Same system as in his Photo app.
  Since 2026-12-05 the button and popover are drawn exactly like Photo's: 26 pt button with the
  Hugeicons refresh glyph, the progress ring on its own edge, Photo's colours and type.
  Since 2026-12-05 the Build step shows the time spent ("Compiling the app · 4:12") and its bar
  keeps creeping while the last, big parts compile, so a long build no longer looks stuck at 88 %.
  `[profile.hr.package.*]` gives the engine 256 codegen units and the UI 64 at opt-level 3, so
  an incremental build recompiles only what a change touched instead of most of the crate (the
  UI was at 256 units and opt-level 2 for a while; it felt laggy).
- Why: Magnus iterates fast with AI and wants to see changes within seconds, never wait for
  GitHub builds, and never be "updated" back to the original. **Upstream's own updater must stay
  switched off**: it would offer storytold's releases and replace his version.
- Files: `crates/ui-egui/src/hr_update/` (`engine.rs` without UI, `mod.rs` the button, popover,
  toasts; its colours and type are Photo's, from `hr_look`), `apps/vectorcraft-hr/`, `[profile.hr]` in
  `Cargo.toml`, `scripts/fork/setup.ps1`, and the `// fork:` lines in `crates/ui-egui/src/lib.rs`
  (module, `hr_rt`), `app.rs` (`hr_rt`, `hr_update::tick` beside `updates_ui::tick`), `chrome.rs`
  (`hr_update::button` at the end of `trailing`), `dialogs/host.rs` (`hr_update::show` in `pump`),
  `updates_ui.rs` (`Runtime::default` has no updater; `check` opens our popover).
- On sync: keep upstream's updater off, whatever it becomes, and keep ours plugged into the
  title bar and the frame loop. If upstream rebuilds the title bar or adds a theme toggle there,
  put the button at the end of the bar (beside a theme toggle, if one appears). Test:
  `cargo test -p vectorcraft-ui-egui --lib hr_update`.

### App name "Vector" (since 2026-12-04)
- What: the app calls itself "Vector" where Magnus sees it: window and taskbar title, the title
  bar mark's name, the About window, the exe's Windows name (ProductName, FileDescription), and the
  Start menu and desktop shortcut "Vector". Menu items and messages that mention VectorCraft in
  passing (Help › About VectorCraft) are unchanged, so their translations keep working.
- Why: Magnus wants a short name, like "Photo" for his PhotoCraft.
- Files: `APP_NAME` in `crates/ui-egui/src/os_window.rs`, `// fork: app name` lines in
  `crates/ui-egui/src/chrome.rs` and `apps/vectorcraft/build.rs`, title tests in
  `crates/ui-egui/src/chrome/tests.rs`; shortcut name in `scripts/fork/setup.ps1`. Crate, binary
  and folder names, app ids and `%APPDATA%\VectorCraft` stay "vectorcraft" so syncs and settings
  keep working.
- On sync: keep `os_window::APP_NAME = "Vector"`. If upstream adds a new spot that shows the app
  name prominently (a window title, splash, About), use `os_window::name()` there too.

### Vector app icon (since 2026-12-04)
- What: our own app icon, an orange round mark with a Bezier curve, anchor and handles on a cream
  tile, in every size (`.ico` for the exe, `.icns`, hicolor PNGs, the title-bar mark). It is the
  Vector member of Magnus's icon family (Photo's Aperture is the first).
- Why: Magnus's own branding; it must not be replaced by upstream's dragon.
- Files: `assets/app-icon/` (all stable files, with a `fork:` note in its README and LICENSE), the
  app icon rows in `ASSETS.md`. The `vectorcraft-nightly*` files are upstream's, unused. No code
  changes.
- On sync: keep our files in `assets/app-icon/` and our `ASSETS.md` rows. If upstream adds new
  icon sizes or files, render them from our `vectorcraft.svg` (`packaging/icons.sh`).

### Search on Ctrl+Space (since 2026-12-04)
- What: a tap of Ctrl+Space (press and release within half a second, no click, scroll or other key
  in between) opens or closes Search Commands, as in Photo. Held while clicking or dragging,
  Ctrl+Space is still the momentary Zoom tool. Search keeps upstream's own shortcut too. Unlike
  Photo, the box opens where upstream puts it (top centre): its placement lives in craft-libs
  (`CommandPalette`), which this repository doesn't fork.
- Why: Magnus wants the search one quick keypress away, the same in all his apps.
- Files: `crates/ui-egui/src/hr_search_tap.rs` (all logic), `// fork:` lines in `lib.rs` and
  `app.rs` (`hr_search_tap::tick` beside `hr_update::tick`).
- On sync: if upstream gives Ctrl+Space another meaning or changes the momentary view tools, check
  that a tap still searches and a hold still zooms; ask Magnus only if the meaning changed.

### Hugeicons (since 2026-12-05)
- What: the app draws Hugeicons Free (stroke rounded, MIT), like Photo: 165 of the 293 icons in
  its own set, including most tools (Selection and Direct Selection arrows, lasso, type, shapes,
  pen family, knife, rotate, scale, shear, graphs, artboard, slice, measure), pathfinder, align and
  distribute, paragraph alignment and the general icons. Ten tools whose upstream icon is a
  craft-libs catalog icon (star, pencil, eraser, scissors, eyedropper, hand, zoom, magic wand,
  curvature, reflect) get Hugeicons through `hr-*` names in `icons::tool_icon`, since the catalog
  is drawn first and can't be replaced. VectorCraft's own glyphs with no good Hugeicons twin
  (width, warp and liquify tools, symbol tools, gradients, mesh, caps and joins, stroke align,
  rectangle, line...) keep their Tabler or upstream SVG. Every icon is drawn with Photo's 1.75
  stroke (was 1.6). The Selection arrows keep their black and white fills, cut from the Hugeicons
  arrow shapes. Framework controls from craft-libs' catalog (chevrons, close, search) stay Lucide.
  Replaced the Tabler swap of 2026-12-04, which now is the fallback layer.
- Why: Magnus wants the same icon pack as Photo, which is the reference for his app family.
- Files: `crates/ui-egui/src/icon_huge.rs` (generated: the full icon table and the arrow fills),
  `assets/icons/hugeicons/` (SVGs and licence), `scripts/fork/hugeicons.py` (the name map; rerun
  with the npm package to regenerate), `// fork:` lines in `icons.rs` (`APP_ICONS`, `FILLS`,
  `tool_icon`) and `lib.rs`, rows in `ASSETS.md`. `icon_tabler.rs` and `assets/icons/tabler/` stay
  as the fallback the script reads; `icon_tabler.rs` is no longer compiled.
- On sync: run `scripts/fork/tabler_icons.py` then `scripts/fork/hugeicons.py`, so icons upstream
  adds are listed. A new `dc-*` icon keeps its own glyph until it gets a line in the script's
  `RENAME` map; a new Lucide name takes its Hugeicons twin of the same name if one exists. If
  upstream changes a tool's icon name in `tool_icon`, keep our `hr-*` line or drop it.

### Photo's theme and brightness slider (since 2026-12-05)
- What: the whole app wears Photo's one dark theme: Photo's lightened Studio greys, its violet
  accent and its text colours, built as a craft theme at runtime. Preferences › User Interface ›
  **UI Brightness** is Photo's slider, 1 to 10 (default 5), that moves every surface, border and
  text colour together between a darker grey (step 1, panels #232326) and a mid-dark grey (step
  10, panels #36363A). The Brightness levels, Color Scheme and Accent Color rows are hidden; saved
  values for them are kept but not used. (Earlier, 2026-12-04, the app kept VectorCraft Modern in
  Dark and Medium Dark only; the `DARK_ONLY` guards from then stay.)
- Why: Magnus wants Vector to look exactly like Photo, the reference for his app family, with the
  same brightness slider.
- Files: `crates/ui-egui/src/hr_look.rs` (Photo's `studio_tokens` copied as they are, the theme
  file per step, `Tokens` for the fork's own painted controls), the `// fork:` lines in
  `app.rs` (`root_env`: `library_theme`), `lib.rs`, `prefs_dialog/model.rs` (rows hidden, the
  slider row), `prefs_dialog/descriptions.rs`, `uiBrightnessLevel` in
  `crates/engine/src/prefs.rs` (`ui_brightness_level`) and `cmd/prefscmds.rs`. Still from the
  dark-only change: `DARK_ONLY`, `offered` and the guard in `root_theme` in `theme.rs`, tests in
  `prefs_dialog/tests.rs`.
- On sync: keep `library_theme` in `root_env` after upstream's theme choice. If craft-libs renames
  colour roles (`surface.*`, `text.*`, `line.*`, `state.*`, `accent.*`), update `theme_json`; the
  test `hr_look::every_level_is_a_valid_theme` fails if the file is refused. If Photo changes its
  Studio colours, copy them into `Tokens::at` and `lightest`.

### Layouts: one Default plus my own (since 2026-12-04)
- What: the workspace switcher in the title bar, Window › Workspace and Manage Workspaces list one
  built-in workspace, Essentials, shown as **Default**, then Magnus's saved workspaces. Upstream's
  other presets (Essentials Classic, Automation, Layout, Painting, Typography, Web, Touch…) are
  hidden there; a preset that is in use still shows in the switcher until he switches away. New
  Workspace…, Manage Workspaces… (rename, delete) and Reset stay as upstream has them.
- Why: Magnus wants one default and his own layouts, not a list of presets he never chose, as in
  Photo.
- Files: `HR_LAYOUTS`, `hr_listed`, `hr_name` and `// fork:` lines in `menu_items`, `switcher` and
  `manage_entries` in `crates/ui-egui/src/workspaces.rs`. The built-ins themselves are unchanged
  (Preferences' Touch Workspace still works).
- On sync: keep the lists to Default plus saved. If upstream adds presets, they stay hidden by
  `hr_listed`. `HR_LAYOUTS = false` brings upstream's lists back.

### Preferences apply as you change them (since 2026-12-04)
- What: Preferences uses craft's live mode: each change applies at once, and the footer has one
  OK button that closes the window (no Apply or Cancel).
- Why: as in Photo, Magnus wants to see a setting take effect right away and close with one button.
- Files: `.mode(PreferencesMode::Live)` with a `// fork:` line in `show` in
  `crates/ui-egui/src/prefs_dialog.rs`.
- On sync: keep the `.mode(...)` line if upstream rewrites the builder call. If upstream adds its
  own Live/Staged choice, set it to Live.

### Canvas without scroll bars (since 2026-12-04)
- What: the document canvas shows no scroll bars in any screen mode; panning is Space-drag, the
  Hand tool and the wheel. The rotate-view compass sits in the corner without leaving room for them.
- Why: as in Photo, Magnus wants a clean canvas.
- Files: `HR_NO_SCROLL_BARS` and its checks in `scroll_bars` and `clear_of_scroll_bars` in
  `crates/ui-egui/src/canvas.rs`.
- On sync: keep the check at the top of both functions. `HR_NO_SCROLL_BARS = false` brings the
  bars back.

### Alt+wheel leaves the menu bar alone (since 2026-12-04)
- What: letting go of Alt after zooming with Alt+wheel no longer puts the keyboard on the menu
  bar. A plain Alt tap still does.
- Why: Magnus zooms with Alt+wheel all the time (the same fix as in Photo). craft's key stage
  ends a lone Alt tap on other keys, clicks and chords, but not on a wheel turn.
- Files: `crates/ui-egui/src/hr_alt_wheel.rs` (claims the tap through craft's
  `keys::claim_alt_tap` while Alt is held after a wheel turn, and drops it), plus one `// fork:`
  line each in `lib.rs` and `app.rs`.
- On sync: if craft-libs starts counting the wheel itself, delete the module and its two lines.

### Vector art into Photo as a Smart Object (since 2026-12-05)
- What: each update also builds `vectorcraft-cli` and installs it beside the app
  (`%LOCALAPPDATA%\VectorCraftHR\app\current\vectorcraft-cli.exe`). Photo uses it to show and
  edit Illustrator art (AI/PDF/EPS) pasted as a Smart Object. Copy itself needs no change: on
  Windows upstream's Copy already puts SVG (`image/svg+xml`), PDF (`Portable Document Format`,
  also what Photoshop reads), PNG and a bitmap on the clipboard, and Vector opens the file Photo
  hands it (through the `vectorcraft-hr.exe` launcher) and saves back to it.
- Why: Magnus wants the Illustrator → Photoshop workflow between his apps: copy in Vector, paste
  in Photo as a Smart Object, double-click to edit in Vector, save, and Photo updates the layer.
- Files: `CLI` and the `-p CLI` build and copy in `crates/ui-egui/src/hr_update/engine.rs`. The
  rest lives in Photo (`highresno/photocraft`, its UPSTREAM.md entry of the same name).
- On sync: if upstream renames `vectorcraft-cli`, changes its `mcp` conversion commands or the
  clipboard format names, check Photo's `apps/photocraft/src/vector_conversion.rs` and
  `services.rs` still match.

### Title bar like Photo (since 2026-12-05)
- What: the right end of the title bar reads, from the window controls inwards: the update
  button, then Photo's **layout switcher**. The **Discord button and the search button are gone**
  (Ctrl+Space opens Search; Help keeps Discord). The layout switcher is a compact 26 pt control
  (layout icon, name, chevron, an accent dot when the panels moved since the layout was saved)
  whose menu lists Default and each saved workspace with a small picture of its panels, which
  panels it holds, a check on the active one and an "Edited" mark, then Save Changes to "name",
  Revert to Saved (or Reset Default), Save as New Layout…, Rename… and Delete… (both open Manage
  Workspaces, Vector's dialog for them).
- Since 2026-12-05 also Photo's measures: the bar is 38 pt high (`size.bar.title` in
  `theme.rs`), the app mark is a 20 pt square 6 pt before the menus, and there is no Home
  button; a click on the mark shows Home (`chrome.rs` `leading`; `brand::BRAND_KEY` unused).
- Why: Magnus wants the same title bar and layout menu as Photo, without the clutter.
- Files: `crates/ui-egui/src/hr_layout_switcher.rs` (new, from Photo's
  `panels/hr_layout_switcher.rs`), `// fork:` lines in `chrome.rs` (`trailing` filters Discord
  and Search, `Trailing::Switcher`), `lib.rs`, `workspaces.rs` (`hr_listed`, `hr_name`,
  `ESSENTIALS_ID` made `pub(crate)`). Upstream's `workspaces::switcher` stays, unused.
- On sync: if upstream changes the title bar's trailing controls, keep Discord and Search out and
  our switcher in. The pictures read craft-libs' dock `Layout`/`Node`; if those change shape,
  adapt `node` (a `_` arm draws a plain panel).

### Canvas info floats, no bottom bars (since 2026-12-05)
- What: the status bar row and the tool hint row at the bottom of the window are gone, like
  Photo. The zoom % floats in a small pill at the canvas's bottom-left; while the pointer is over
  it (and for 2 s after a new status message) it also shows the artboard's name and size, the
  status message and background work. Drag or type in the zoom to change it. Fit Artboard in
  Window is a single floating icon at the bottom-right. Window › Status Bar still shows or hides
  them. Upstream's status bar readouts (rotation, artboard navigator, X/Y, render times, snapping
  toggles) and the tool hints are not shown; the commands stay in the menus.
- Why: Magnus found the two bottom rows took far too much room and wants the canvas to fill the
  window, as in Photo.
- Files: `crates/ui-egui/src/chrome/hr_canvas_info.rs` (new, from Photo's
  `canvas/canvas_overlay.rs`; `REPLACES_BARS`), `// fork:` lines in `chrome.rs` (module),
  `chrome/status_bar.rs` (`busy_labels` readable by it), `canvas.rs` (draws it after the
  document), `app.rs` (the `status` and hint `bottom` slots hidden).
- On sync: keep both rows hidden. If upstream adds status bar content that matters, add it to the
  pill. `REPLACES_BARS = false` brings the rows back.

### New Document like Photo (since 2026-12-05)
- What: File › New (Ctrl+N) opens Photo's New Document dialog instead of upstream's: cards on
  the left (Square 1024 × 1024 px, Full HD 1920 × 1080 px, Last used, presets saved with Add;
  right-click › Delete on a saved one; double-click creates) and Preset Details on the right with
  only what a vector document needs: Name + Add, Width/Height with Units, Orientation,
  Artboards, Color Mode, Raster Effects, Background Contents. The two sizes take their other
  settings from the Web 1920×1080 preset. Create runs `file.new`, Add `file.newPresets.save`.
  Upstream's category tabs, bleed, More Settings and Manage Profiles are not shown.
- Why: Magnus wants the same New Document as Photo in every app, with the settings relevant to
  each.
- Files: `crates/ui-egui/src/hr_new_doc.rs` (new; also the Home screen's cards), `// fork:` lines
  in `lib.rs` (module; `dialog_open` counts it, so shortcuts wait while it shows), `app.rs`
  (drawn after Preferences), `dialogs/new_document.rs` (`open` shows ours outside tests, so
  upstream's tests still see upstream's dialog).
- On sync: if `file.new`'s params or `DocSettings` change, update `PARAMS` and the fields. New
  Without Dialog stays upstream's.

### Home like Photo (since 2026-12-05)
- What: the Home screen is Photo's: one centred column with the Vector icon and name, the New
  Document cards (one click creates), and Recent as a grid of cards with previews (a native
  file's embedded preview, else its first artboard drawn) or as a list, with a hover × and
  right-click Remove from Recent / Clear Recent Files, and a last card that opens File › Open.
  Double-clicking the blank background opens a file too. Upstream's templates, community links
  and Learn section are gone.
- Home is clean like Photo's: while it shows, the dock hides every panel and the Tools rail
  (`panel_docking.rs`, `HidePanels::All`) and the control bar is not drawn (`app.rs`).
- Why: Magnus disliked upstream's Home and wants Photo's in every app.
- Files: `crates/ui-egui/src/canvas/hr_home.rs` (new), `// fork:` lines in `canvas.rs` (module,
  the call instead of `home`, upstream's `home.rs` kept but unused).
- On sync: keep the call to `hr_home::home`. If upstream changes how recent files are kept
  (`io::recent_files`, `ui.recent_files`) or opened (`io::open_reporting`), follow it there.

### Toolbar like Photo (since 2026-12-05)
- What: the Tools panel is drawn like Photo's toolbar, to the point: 50 pt wide (88 with two
  columns), Photo's header row at the top (chevrons switch one or two columns, the panel icon moves
  the toolbar to the other side) drawn over the dock column's own bar, 36 pt buttons 3 pt apart
  (2 pt between columns) with 19 pt icons, the active tool in the accent's soft fill and edge, a
  corner triangle on a group with more tools, Photo's hairlines between groups (4 pt, a line inset
  8 pt, 4 pt), the group's tools in a flyout beside it (right-click, hold, or drag off). "…" opens
  Edit Toolbar. Under the tools, as in Photo: square colour chips (21 pt, the back one 12 pt over;
  Fill in front-left, Stroke as a frame, the active one in front; click makes it active, double
  click opens the Color Picker), Default Fill and Stroke at the top left and Swap at the top right,
  then Draw Mode (cycles) and Screen Mode (cycles; right-click or hold lists the modes), and the
  violet wash at the bottom in dark looks. The Color / Gradient / None chips are gone (`,` `.` `/`
  still work); dropping a swatch on the chips is not supported (drop it on art or use the panels).
- Why: Magnus wants the left toolbar to look identical to Photo's.
- Files: `crates/ui-egui/src/toolbar/hr_rail.rs` (new), `// fork:` lines in `toolbar.rs` (module,
  `show_rail` hands the Tools panel to it, `dock_grid` gives it Photo's widths), `panel_docking.rs`
  (`ColumnCards::None` so the column stands flush with the window edge instead of as a floating
  card; `area_top`, which tells the rail where the column starts so Photo's header covers the dock
  column's « bar and grip),
  `icon_huge.rs` + `scripts/fork/hugeicons.py` (`hr-panel-left`/`hr-panel-right`). Upstream's
  craft rail still draws custom toolbars, torn-off groups, and the Tools panel while Edit Toolbar
  or a Learn tutorial uses it, and under Window › Toolbars › Compact (upstream widths).
- On sync: if upstream changes `slots`, `shown_tool`, `slot_id`, the tool commands, the column
  bar's height (`size.bar.column`, 14) or `window.toolbarColumns`, follow it in `hr_rail.rs`.
  Removing the fork lines in `show_rail` and `dock_grid` brings upstream's rail back.

### Tool icon cursors (since 2026-12-05)
- What: on the canvas every tool shows Photo's pointer: a small modern arrow (light, dark edge)
  with the tool's toolbar icon in a white box below and to the right; the click lands on the
  arrow's tip. General › "Crosshair Pointer with Tool Icon" (and Use Precise Cursors / Caps
  Lock) swaps the arrow for a small crosshair. As in Photo the arrow is an OS cursor bitmap
  (it follows the hardware pointer with no lag) and the icon box is painted beside it, fading out
  while a mouse button is held. (The first version compared pass numbers in the output hook one
  pass too late, so it always fell back to a plain crosshair.) Pointers that carry meaning keep upstream's: Pen +/−/close/
  continue, copy and move badges, resize/rotate/shear, type I-beams, hand, zoom, eyedropper,
  eraser and blob brush circles, and the marked pencil/blend/shape builder pointers.
- Why: Magnus wants the same cursor method as Photo, which feels much smoother.
- Files: `crates/ui-egui/src/hr_cursor.rs` (new, from Photo's `canvas/tool_cursor/hr_icon.rs`),
  `// fork:` lines in `lib.rs` (module), `canvas/tool_adapter.rs` (`cursor` asks it first),
  `crates/ui-egui/Cargo.toml` (`egui_extras` as a normal dependency, already in the lock), the
  pref `crosshairToolPointer` (`prefs.rs`, `cmd/prefscmds.rs`, `prefs_dialog/descriptions.rs`).
- On sync: if upstream adds cursors, decide in `plain` whether they get the box. If upstream
  starts using `CursorIcon::Cell`, pick another marker.

### Folders in Layers (since 2026-12-05)
- What: layers that hold other layers are folders, as in Photo: they show a folder icon instead of
  a thumbnail; layers of art keep their thumbnails. The footer's former "Create New Sublayer" (+)
  is "Create New Folder" with a folder-plus icon. A click collects the highlighted rows, else the
  layers that hold the selected art, into a new folder at their own level (`layer.collectInNew`);
  with nothing highlighted or selected it makes a new top-level layer (`layer.new`). Alt and
  Ctrl/Cmd+Alt keep upstream's sublayer options. Rows drag in and out of folders as before.
- Why: Magnus wants to make folders in Layers like in Photo; upstream's sublayer button and
  thumbnails didn't read as folders.
- Files: `// fork:` lines in `crates/ui-egui/src/panels/layers/controls.rs` (`footer_pick`,
  `footer`) and `panels/layers/model.rs` (`node_info`).
- On sync: keep the two lines; if upstream changes the footer's actions, keep the folder one.

### F fits the current artboard (since 2026-12-05)
- What: F runs a new command, View "Fit Current Artboard" (`view.fitCurrentArtboard`): it makes
  the artboard under the pointer the active one (the active one stays when the pointer is off the
  canvas or between artboards) and fits it in the window. Screen Mode has no default key now (the
  toolbar button and View › Screen Mode still cycle it; Shift+F is still Presentation Mode).
- Why: Magnus wants F to frame the artboard he works in, as F fits the canvas in Photo.
- Files: `crates/ui-egui/src/menus/ui_commands.rs` (new entry, Screen Mode's key cleared),
  `menus/run.rs` (the command), `menus/state.rs` (enabled with a document),
  `toolbar/hr_rail.rs` (tooltip).
- On sync: if upstream gives F or `view.fitCurrentArtboard` another meaning, keep ours on F.

## Log

Newest first.

### 2026-12-04: base v0.25.2

- Created this repository from upstream tag `v0.25.2` (`b8e28a9f7`), full history.
- Nothing skipped.
