# SDKWork GitHub
repository-kind: application

GitHub integration application for repository management, issues, feature checklists, and planning.

## Layout

- `apps/sdkwork-github-pc/` — PC React application surface
- `apis/` — OpenAPI contract authorities
- `crates/` — Rust API server, route crates, services, repositories
- `database/` — `sdkwork-database` lifecycle assets
- `sdks/` — SDK families and route manifests

Standards: `../sdkwork-specs/README.md`

## Commands

```bash
pnpm dev
pnpm check
pnpm verify
```

## Documentation Canon

- [docs/README.md](docs/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)

## Application Roots

- [apps directory index](apps/README.md)

<!-- sdkwork:open-source:start -->
## License

This repository is licensed under `AGPL-3.0-or-later`; see [LICENSE](LICENSE). When a `COMMERCIAL-LICENSE.md` file is present, it governs commercial licensing terms.

SDK integration documentation starts at [sdks/README.md](sdks/README.md). Family-level agent guides live at `sdks/<family>/AGENTS.md` with machine-readable capability indexes at `sdks/<family>/sdk-capabilities.json`.
<!-- sdkwork:open-source:end -->
