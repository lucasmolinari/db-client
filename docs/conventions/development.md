# Development Conventions

## Scope

- Implement only approved work. Planning and answering questions do not authorize application code.
- Keep each change small enough to review. Stop at an agreed review point when a change cannot remain small.
- Do not refactor, rename, format, or change dependencies outside the task.
- Report unrelated problems instead of changing them.

## Rust

- Prefer direct, idiomatic Rust and established egui patterns.
- Use clear domain names and structure instead of code comments.
- Create a function when it owns a meaningful operation or has several real callers, not to fragment linear code.
- Keep shared shell behavior independent of DBMS-specific behavior.
- Ask before adding or changing a dependency.

## UI

- The project owner decides whether a UI looks and behaves correctly.
- Show every visual or interaction change for review before marking it complete.
- Do not add, restyle, rename, or reorganize UI without approval.
- Every interaction needs a keyboard path and visible focus state.

## Tests

- Give every permanent test one concrete behavior or regression to protect.
- Test behavior, boundaries, transitions, and errors that matter to users.
- Do not test trivial code, framework behavior, forwarding, or source wording.
- Ask when the value of a test is unclear.
