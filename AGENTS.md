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
- `DB Client` is the working name. Keep the display name centralized when application code is added.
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
- [latte-db-client-v2.html](latte-db-client-v2.html): visual reference only, not a UI specification.

The Cargo workspace contains only crate scaffolds. Its accepted boundaries are documented in [decision 0003](docs/decisions/0003-workspace-boundaries.md).

## Current commands

- `cargo run -p db-client-app`
- `cargo check --workspace`
- `cargo test --workspace`
