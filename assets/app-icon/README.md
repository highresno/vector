# Vector app icon

<!-- fork: Magnus's own branding. Keep this icon when syncing with upstream, even if upstream
changes its icon. -->

**Vector**: a Bezier curve with its anchor and handles across a round orange mark, on a soft cream
tile. It belongs to the same family as Magnus's Photo icon (Aperture): a round mark, three shades of
one colour, thin tile-coloured cuts between the parts. Each app has its own colour and symbol.

## Palette

| Colour | Hex | Used for |
|---|---|---|
| Tile | `#FFF4E8` | background, the curve and the handle line |
| Dark | `#E0570B` | left half of the mark |
| Mid | `#F2772E` | right half of the mark |
| Light | `#FF9A55` | handle ends and the anchor |

## Geometry

A 512-unit tile (`viewBox="0 0 512 512"`, the 1024-unit artwork scaled by 0.5), rounded square with
`rx=228` (in 1024 units), no border. The mark is a circle of radius 320 (1024 units) at the centre.
The macOS renders pad it onto Apple's 824/1024 icon grid; the Windows and Linux renders use the whole
tile.

## Provenance

Original artwork drawn for this repository as code-generated SVG (2026-12-04). No third-party
material. License: see `LICENSE.txt`.

## Files

- `vectorcraft.svg`: canonical master. `vectorcraft-small.svg`: the same artwork; also the hicolor
  scalable icon.
- `vectorcraft-1024.png`: full tile, 1024 px. `vectorcraft-macos-512.png`: with Apple's margin, the
  runtime Dock icon.
- `vectorcraft.icns`, `vectorcraft.ico` (16 to 256 px, embedded in the `.exe` by
  `apps/vectorcraft/build.rs`), `hicolor/<size>/apps/ai.storyteller.vectorcraft.png` (16 to 512;
  the 128 one is the brand mark in the title bar and About box).
- `vectorcraft-nightly*`: upstream's Nightly art, unused here.

## Regenerate

Replace `vectorcraft.svg` (and `vectorcraft-small.svg`), then run `packaging/icons.sh` (needs `resvg`).
