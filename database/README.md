# Database

See docs/root-layout.md.

## Initialization state

This module is in **initialization state** for greenfield deployments:

1. **Baseline**: `database/ddl/baseline/{engine}/0001_github_baseline.sql` contains the consolidated DDL snapshot for the GitHub catalog, OAuth, and tracker tables.
2. **Migrations** - `database/migrations/{engine}/` carries 2 ordered incremental migration(s); the committed baseline plus these migrations replay to the current contract.
3. **Drift**: run `pnpm db:drift:check` before release.

## Commands

```bash
pnpm run db:validate
pnpm run db:materialize:contract
pnpm run db:plan
pnpm run db:init
pnpm run db:migrate
pnpm run db:seed
pnpm run db:status
pnpm run db:drift:check
```
