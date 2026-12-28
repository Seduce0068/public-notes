# AGENTS.md

Guidelines for AI coding agents and contributors working in `public-notes`.

## Tier 0 Public Boundary (Mandatory)

This is a **public knowledge base** synced and curated from technical notes. Never commit:

- Personal usernames, home directory paths (e.g., `/home/<real-user>`), private domains, or Tailscale hostnames
- Private repository names (mask as `<private-notes-repo>` when referenced in evals), internal tokens,
  API keys, or `.env` files
- Private chat logs (`chats/`) or unredacted session transcripts

## OKF Document Rules

Content files under `adr/`, `notes/`, and `reports/` follow Open Knowledge Format (OKF):

- Required frontmatter keys: `type`, `title`, `description`, `tags` (1-5 lowercase kebab-case),
  `generated.by`, and `generated.at` (RFC 3339 with explicit numeric offset, e.g., `+09:00`, never `Z`).
- Directory-to-type mapping: `adr/` -> `ADR`, `notes/` -> `Note`, `reports/` -> `Report`.
- Allowed `status` values: `draft`, `review`, `approved`, `deprecated`.
- First body line after frontmatter must be an `##` heading.
- Reserved root/index files (`README.md`, `AGENTS.md`, `index.md`, `*/index.md`) have no frontmatter
  and start with a `#` heading.
- Markdown linting follows `.markdownlint.jsonc` (`MD013` line length 120, code blocks and tables exempt;
  `MD024` siblings only).

## Verification Before Opening a PR

CI (`.github/workflows/okf-check.yml`) is the source of truth for merge gates. Run the matching
checks locally before committing:

```bash
npx --yes markdownlint-cli@0.49.1 -c .markdownlint.jsonc --dot \
  notes/ adr/ reports/ templates/ README.md AGENTS.md index.md
rustc --edition 2021 -O scripts/okf-validate.rs -o /tmp/okf-validate && /tmp/okf-validate
rustc --edition 2021 -O scripts/okf-index.rs -o /tmp/okf-index && /tmp/okf-index --check
for s in okf-validate okf-index okf-find; do
  rustc --edition 2021 --test "scripts/${s}.rs" -o "/tmp/test-${s}" && "/tmp/test-${s}"
done
betterleaks dir . --no-banner
```

Regenerate indexes with `rust-script scripts/okf-index.rs` whenever adding, removing, or updating
titles/descriptions/status of content documents.
