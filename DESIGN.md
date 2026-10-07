# DB Client — Design Philosophy

DB Client is a native database client. PostgreSQL is the first supported DBMS; MySQL and SQLite are planned. This document describes how the application should feel and why.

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

Coffee is the identity. The palette comes from the drink: espresso for text, roast for accents, milk and latte for surfaces, crema for selection.

- Never pure black and never pure white. Both are harsh for long sessions.
- Light mode is warm and creamy. Dark mode is deep roast, not neutral gray.
- Contrast is low in chrome and high in data.
- Color carries meaning, not decoration:
  - one warm accent for selection, focus and primary action
  - amber for primary keys
  - a cool blue for foreign keys, so relationships read as "links" against the warm base
  - a muted red-brown for rows marked for deletion
  - a soft green for newly created rows
- Colors are defined once, by role, in the theme. Components ask for a role, never a raw value.
- The app follows the system light or dark setting.

## Typography

- Three voices, each with one job: a serif for titles and prose, a system sans for controls, and a monospace for anything that is data or code.
- If it is something the person could copy into a query, it is monospace.
- Small sizes, generous spacing. Density comes from tight rows, not tiny text.
- Hierarchy comes from weight and color before size.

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
