# Icon production

Task spec for agents asked to produce icons, favicons or in-app glyphs.

## Reusable desktop assets

Keep app icons minimal and reusable across desktop platforms in `brand/assets/icons/`:

| File | Use | Treatment |
|---|---|---|
| `app-icon.svg` | Linux scalable icon and vector master | Full-bleed square, Paper gaps |
| `app-icon-macos.svg` | macOS vector master | 824 px rounded body on 1024 canvas, transparent margin |
| `app-icon.png` | Window icon (`eframe`) and Linux desktop entry (512 × 512) | Full-bleed square |
| `app.ico` | Windows executable and installer | Multi-resolution full-bleed bundle |
| `AppIcon.icns` | macOS `.app` bundle | Multi-resolution rounded-body bundle |

## Rules for all app icons

- The mark fills the icon. No Ink border, no frame, no wordmark.
- Gaps between tiles are Paper in opaque icons and transparent in favicons and tray icons.
- Never bake platform masks into iOS or Android assets. macOS gets its rounded body from the macOS master only.
- On macOS `.icns`: on a Mac, run `iconutil -c icns AppIcon.iconset` for a native build. The generated `.icns` is a ready fallback.

## UI glyph icons (toolbar, sidebar, menus)

- Square viewBox 24 × 24, 1.5 px stroke, square caps and miter joins to echo the tile geometry.
- Single color via `currentColor`. Default Ink on Paper, Paper on Ink.
- Color is added only for meaning: red for primary or critical, blue for selection or info, green for success, yellow for highlight.
- Never rely on color alone. Pair state glyphs with a label.
- No gradients, shadows, outlines on the mark, or rotation.
- Illustrative empty-state art may use the full palette, including Pink and Purple, as flat color blocks on the 3 × 3 grid.

## Acceptance checklist

- Tile colors and positions match `tokens.json` → `mark.tiles`.
- Hex values come from tokens, never eyeballed.
- Mark remains legible at 16 px. Small sizes use integer-snapped tiles from the build script, never downscaled masters.
- Clear space of one tile around the mark in any lockup.
- Ink-only mark on red or yellow backgrounds.
