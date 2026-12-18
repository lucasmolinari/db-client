# Mosaic — Design Philosophy

Mosaic is a native database client. PostgreSQL is the first supported DBMS; MySQL and SQLite are planned. This document describes how the application should feel and why, alongside the Mosaic brand guidelines in [brand/](brand/README.md).

## The idea

A database client is somewhere you spend hours. It should feel like a good café table: warm, calm, uncluttered, with everything you need within reach and nothing you don't.

## Principles

1. **Simple over powerful.** Every feature competes with clarity. If something needs a new panel, a new mode or a settings page, question it first. Removing is a valid way to improve.
2. **One obvious place for everything.** A person should never wonder where something lives. Similar things look and behave the same everywhere.
3. **Keyboard first, mouse friendly.** Frequent actions have shortcuts. Every interactive element is reachable and usable without a mouse, and the mouse path is never worse than a typical app.
4. **Data is the star.** Chrome stays quiet so data stays readable. Decoration never competes with content.
5. **Calm by default.** No flashing, no bouncing, no surprise dialogs. The app should lower the person's heart rate, not raise it.
6. **Honest state.** What the person sees is what is true. Pending changes, selection, focus and errors are always visible and never ambiguous.
7. **Native, not web-like.** It should feel fast, direct and at home on the desktop: instant response, crisp text, no loading spinners for local work.

## Color

The workspace is neutral (Paper for light mode, Ink for dark mode). Color carries meaning, not decoration. See [brand/docs/02-color.md](brand/docs/02-color.md) and [brand/tokens/](brand/tokens/tokens.json) for the full palette and tokens.

- Never pure black and never pure white. Both are harsh for long sessions.
- Light mode uses Paper surfaces; dark mode uses Ink surfaces, with Warm Gray for secondary text and rules.
- Contrast is at least 4.5:1 for normal text and 3:1 for large text and UI components.
- Color carries meaning, not decoration:
  - Mosaic Red sparsely for the primary action, active connection, or critical alert
  - Signal Yellow for highlights, badges, and empty-state accents (never a long-form text background)
  - Mosaic Blue for links, selection, focus rings, and informational states
  - Success Green for success, connected, and saved states
  - Studio Pink and Studio Purple are illustrative accents only and never appear in product UI chrome
- Color is never the only signal. Pair it with an icon, label, or text state.
- Colors are defined once, by role, in the theme from `brand/tokens/`. Components ask for a role, never a raw hex value.
- The app follows the system light or dark setting.

## Typography

- Three voices, each with one job ([brand/docs/03-typography.md](brand/docs/03-typography.md)): Space Grotesk for display and major headings, Inter for interface and prose, and JetBrains Mono for SQL, identifiers, values, file paths, and data cells.
- If it is something the person could copy into a query, it is monospace.
- Small sizes, generous spacing. Density comes from tight rows, not tiny text.
- Hierarchy comes from weight and color before size.
- Sentence case for UI labels; uppercase only for compact metadata.

## Shape and surface

- Soft, small radii. Nothing sharp, nothing pill-shaped.
- Thin one-pixel borders instead of shadows. Depth is flat and quiet.
- Surfaces step lightly between layers: background, panel, card. Each step is barely noticeable.
- Whitespace is used to group. Lines are used sparingly.

## Interaction

- Selection is always visible, including when focus is elsewhere.
- Destructive actions are marked first and applied later. Nothing is lost by a single keystroke.
- Related controls sit together. A control that affects a thing lives next to that thing.
- Feedback is immediate and local: the thing that changed is the thing that reacts.
- Motion is rare, short and functional. It explains a change; it never entertains.

## Language

- Plain, short and literal. Say "Delete" not "Remove item from dataset".
- Use the database's own words (schema, table, column, row) without translating or softening them.
- Errors say what happened and what to do, in one sentence.

## Rules for agents

- Treat this document as the source of truth for taste. When in doubt, choose the simpler, quieter option.
- Do not add features, panels, settings or toolbars that were not requested.
- Do not restyle, rename or reorganize existing UI without being asked.
- Never hardcode colors, sizes or fonts in components. Use the theme.
- Reuse existing components before creating new ones.
- Every new interactive element needs a keyboard path and a visible focus state.
- Write idiomatic Rust. Do not add comments to code.
- PostgreSQL is the first implementation. Keep shared UI independent of DBMS-specific behavior; MySQL and SQLite will have their own feature implementations.
