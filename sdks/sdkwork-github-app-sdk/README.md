# sdkwork-github-app-sdk

Application SDK family for GitHub integration app-api operations.

Generate:

```bash
pnpm run sdk:generate
```

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=6ea8b9213cf12d352f37f8c815037f03f11b1d0e17ea9f2c5d6bfe66bee52b99 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | Github App Sdk |
| SDK family | `sdkwork-github-app-sdk` |
| SDK owner | `sdkwork-github` |
| API authority | `sdkwork-github-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous, dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `github.repositories` | `list` | `GET /app/v3/api/github/repositories` | dual-token | `github.repositories.list` | List tracked GitHub repositories. |
| `github.repositories` | `sync` | `POST /app/v3/api/github/repositories/sync` | dual-token | `github.repositories.sync` | Sync repositories from GitHub. |
| `github.issues` | `list` | `GET /app/v3/api/github/issues` | dual-token | `github.issues.list` | List GitHub issues. |
| `github.issues` | `sync` | `POST /app/v3/api/github/issues/sync` | dual-token | `github.issues.sync` | Sync issues from GitHub. |
| `github.plans` | `list` | `GET /app/v3/api/github/plans` | dual-token | `github.plans.list` | List feature plans and checklists. |
| `github.catalog` | `bootstrap` | `POST /app/v3/api/github/catalog/bootstrap` | dual-token | `github.catalog.bootstrap` | Bootstrap notable public GitHub repositories, issues, and plans. |
| `github.integration` | `list` | `GET /app/v3/api/github/integration` | dual-token | `github.integration.list` | Get GitHub integration link status. |
| `github.integration` | `create` | `POST /app/v3/api/github/integration` | dual-token | `github.integration.create` | Link GitHub integration credentials for the current tenant scope. |
| `github.integration` | `delete` | `DELETE /app/v3/api/github/integration` | dual-token | `github.integration.delete` | Revoke linked GitHub integration credentials. |
| `github.integration.oauth` | `begin` | `POST /app/v3/api/github/integration/oauth/begin` | dual-token | `github.integration.oauth.begin` | Begin GitHub OAuth linking for the current tenant scope. |
| `github.integration.oauth` | `callback` | `GET /app/v3/api/github/integration/oauth/callback` | anonymous | `github.integration.oauth.callback` | Complete GitHub OAuth linking callback. |
| `github.tracker.issues` | `list` | `GET /app/v3/api/github/tracker/issues` | dual-token | `github.tracker.issues.list` | List tracker issues. |
| `github.tracker.issues` | `create` | `POST /app/v3/api/github/tracker/issues` | dual-token | `github.tracker.issues.create` | Create a tracker issue. |
| `github.tracker.issues` | `retrieve` | `GET /app/v3/api/github/tracker/issues/{issue_id}` | dual-token | `github.tracker.issues.retrieve` | Get tracker issue detail. |
| `github.tracker.issues` | `update` | `PATCH /app/v3/api/github/tracker/issues/{issue_id}` | dual-token | `github.tracker.issues.update` | Update a tracker issue. |
| `github.tracker.issues.comments` | `list` | `GET /app/v3/api/github/tracker/issues/{issue_id}/comments` | dual-token | `github.tracker.issues.comments.list` | List comments for a tracker issue. |
| `github.tracker.issues.comments` | `create` | `POST /app/v3/api/github/tracker/issues/{issue_id}/comments` | dual-token | `github.tracker.issues.comments.create` | Create a comment on a tracker issue. |
| `github.tracker.issues.votes` | `create` | `POST /app/v3/api/github/tracker/issues/{issue_id}/votes` | dual-token | `github.tracker.issues.votes.create` | Toggle vote on a tracker issue. |
| `github.tracker.issues.votes` | `retrieve` | `GET /app/v3/api/github/tracker/issues/{issue_id}/votes/status` | dual-token | `github.tracker.issues.votes.retrieve` | Check if current user has voted. |
| `github.tracker.labels` | `list` | `GET /app/v3/api/github/tracker/labels` | dual-token | `github.tracker.labels.list` | List tracker labels. |
| `github.tracker.labels` | `create` | `POST /app/v3/api/github/tracker/labels` | dual-token | `github.tracker.labels.create` | Create a tracker label. |
| `github.tracker.milestones` | `list` | `GET /app/v3/api/github/tracker/milestones` | dual-token | `github.tracker.milestones.list` | List tracker milestones with progress. |
| `github.tracker.milestones` | `create` | `POST /app/v3/api/github/tracker/milestones` | dual-token | `github.tracker.milestones.create` | Create a tracker milestone. |
| `github.tracker.milestones` | `list` | `GET /app/v3/api/github/tracker/milestones/{milestone_id}/issues` | dual-token | `github.tracker.milestones.list` | List issues in a milestone. |
| `github.tracker.roadmaps` | `list` | `GET /app/v3/api/github/tracker/roadmaps` | dual-token | `github.tracker.roadmaps.list` | List tracker roadmaps. |
| `github.tracker.roadmaps` | `create` | `POST /app/v3/api/github/tracker/roadmaps` | dual-token | `github.tracker.roadmaps.create` | Create a tracker roadmap. |
| `github.tracker.roadmaps` | `retrieve` | `GET /app/v3/api/github/tracker/roadmaps/{roadmap_id}` | dual-token | `github.tracker.roadmaps.retrieve` | Get tracker roadmap detail with items. |
| `github.tracker.roadmaps` | `update` | `PATCH /app/v3/api/github/tracker/roadmaps/{roadmap_id}` | dual-token | `github.tracker.roadmaps.update` | Update a tracker roadmap. |
| `github.tracker.roadmaps.items` | `create` | `POST /app/v3/api/github/tracker/roadmaps/{roadmap_id}/items` | dual-token | `github.tracker.roadmaps.items.create` | Add an issue to a roadmap. |
| `github.tracker.roadmaps.items` | `delete` | `DELETE /app/v3/api/github/tracker/roadmaps/{roadmap_id}/items/{item_id}` | dual-token | `github.tracker.roadmaps.items.delete` | Remove an item from a roadmap. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/github-app-sdk` | `npm install @sdkwork/github-app-sdk` | `sdkwork-github-app-sdk-typescript` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-app-capability | `sdkwork-iam-app-api` | `/app/v3/api` | typescript: @sdkwork/iam-app-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [github-app-sdk-integration/SKILL.md](skills/github-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-github-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-github-app-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
