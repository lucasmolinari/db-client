# Documentation Conventions

## Navigation

`AGENTS.md` is the single map for agents. It links to indexes and sources of truth rather than listing every feature. `README.md` is the short human overview and does not contain workspace or feature specifications.

## Language

Read `GLOSSARY.md` before naming code or documentation. Ask when a project term is missing or ambiguous, then add the resolved term. Point out code or docs that conflict with the glossary.

Glossary entries stay short: canonical term, meaning, avoided synonyms when useful, and the feature or decision document where the concept lives.

## Decisions

Record an accepted decision when changing it would be costly, its reason is not obvious from code, and real alternatives were rejected. Keep records short: decision, reason, and rejected options. Read existing records before proposing a conflicting change and tell the project owner before reopening one.

## Features

`docs/features/` contains one document per user capability. A document defines intended behavior and names its planned or current code paths. Use DBMS-specific sections when behavior differs. `ROADMAP.md` alone tracks implementation status.

Update the matching feature document in the same change whenever behavior changes. Give every crate and major module a short README that states its purpose, responsibilities, and allowed dependencies when that crate or module is created.
