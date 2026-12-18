# Applications

Bold color belongs in deliberate brand moments. The working surface stays clean and information-dense.

## Rules

- Paper is the default light theme. Offer an Ink dark theme with equivalent hierarchy.
- Red only for the primary action or a critical state. Never ambient decoration.
- Yellow for selected or highlighted elements, badges, onboarding and empty states.
- Table, editor and schema views stay neutral.
- Full-color logo in marketing. Compact mark in product chrome.

## Reference layout (desktop app)

- Top: command palette trigger, "Search connections, tables, columns, commands…", shortcut Cmd + K
- Sidebar: CONNECTIONS list (production-db, analytics_staging, local_dev)
- Editor: monospace SQL, Run action with shortcut hint
- Footer of results: "1,248 rows · 84 ms"

Sample query used in reference:

```sql
SELECT id, name, plan
FROM users
WHERE created_at > NOW() - INTERVAL '30 days';
```
