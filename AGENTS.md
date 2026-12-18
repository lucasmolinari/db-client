# Agent Map

## Before changing anything

1. Read [GLOSSARY.md](GLOSSARY.md) and use its terms.
2. Read the relevant records in [docs/decisions/](docs/decisions/). Do not reopen an accepted decision without telling the project owner.
3. Find product behavior through the [feature catalog](docs/features/README.md).
4. Check [ROADMAP.md](ROADMAP.md) before treating documented behavior as implemented.
5. Read [DESIGN.md](DESIGN.md) before UI work.

## Hard rules

- Use Rust, egui, and eframe. The UI framework decision is final.
- PostgreSQL is first. MySQL and SQLite are planned. Shared shell code must not assume one DBMS; feature views may be DBMS-specific.
- `Mosaic` is the product name. Keep the display name centralized when application code is added.
- The project owner decides UI quality and UX. Show every UI change for approval.
- Update the matching feature document whenever behavior changes.
- Add or change glossary terms when project language changes.
- Do not add dependencies without approval.
- Do not add code comments. Use names and structure to carry meaning.
- Keep changes small. Do not refactor, rename, format, or reorganize unrelated code.
- Add tests only for behavior that matters or is easy to break.

## Project map

- [README.md](README.md): short human overview.
- [DESIGN.md](DESIGN.md): visual and interaction principles.
- [GLOSSARY.md](GLOSSARY.md): canonical project language.
- [ROADMAP.md](ROADMAP.md): implementation status and order.
- [docs/decisions/](docs/decisions/): accepted architectural and product decisions.
- [docs/features/](docs/features/): intended behavior by user capability.
- [docs/conventions/](docs/conventions/): development and documentation conventions.
- [crates/db-client-app/](crates/db-client-app/): native frontend and executable.
- [crates/db-client-core/](crates/db-client-core/): headless product workflow.
- [crates/db-client-drivers/](crates/db-client-drivers/): DBMS drivers.
- [brand/README.md](brand/README.md): Mosaic brand guidelines, tokens, and assets.

## Mosaic brand

Read the relevant file in `brand/` before touching UI, copy, icons, or assets:

| Task | Read |
|---|---|
| Colors, theming | [02-color.md](brand/docs/02-color.md), [tokens.css](brand/tokens/tokens.css) |
| Fonts, text styles | [03-typography.md](brand/docs/03-typography.md) |
| Logo, app icon, favicon | [04-logo-and-icons.md](brand/docs/04-logo-and-icons.md) |
| Layout, density, motion | [05-product-visual-language.md](brand/docs/05-product-visual-language.md) |
| UI copy, errors, dialogs | [06-voice-and-writing.md](brand/docs/06-voice-and-writing.md) |
| Screens and themes | [07-applications.md](brand/docs/07-applications.md) |
| Producing any icon | [08-icon-production.md](brand/docs/08-icon-production.md) |

Brand rules:
- Use tokens from `brand/tokens/`. Never hardcode hex values.
- Workspace surfaces are neutral (Paper or Ink). Color carries meaning only.
- Red only for the primary action, active connection, or critical alert.
- Yellow for highlights, badges, and empty states. Blue for links, selection, and focus.
- Pink and Purple never appear in product chrome.
- Color is never the only signal. Pair with an icon or text.
- Contrast at least 4.5:1 for normal text, 3:1 for large text and UI components.
- Space Grotesk for display, Inter for UI, JetBrains Mono for SQL, identifiers, values, and data cells.
- Sentence case for UI labels. Uppercase only for compact metadata.
- Motion 120–180 ms. Never animate data.
- UI copy: name the object, state the outcome, offer the next action. Plain verbs. No marketing language. Errors are guidance, not blame.
- Never alter, recolor, rotate, outline, shadow, or gradient the mark.
- Use only the SVGs in `brand/assets/`. Do not redraw the mark.
- App icons are the mark filling the whole icon. Never add an Ink frame or padding.
- For producing icons: read [08-icon-production.md](brand/docs/08-icon-production.md), reuse the consolidated icons in `brand/assets/icons/` (`app-icon.svg`, `app-icon-macos.svg`, `app-icon.png`, `app.ico`, `AppIcon.icns`) with colors from [tokens.json](brand/tokens/tokens.json), use 24 × 24 viewBox / 1.5 px stroke / square caps / `currentColor` for new UI glyphs, and verify against the acceptance checklist.

The Cargo workspace contains only crate scaffolds. Its accepted boundaries are documented in [decision 0003](docs/decisions/0003-workspace-boundaries.md).

## Current commands

- `cargo run -p db-client-app`
- `cargo check --workspace`
- `cargo test --workspace`
