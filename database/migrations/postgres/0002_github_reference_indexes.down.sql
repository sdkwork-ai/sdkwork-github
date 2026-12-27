-- sdkwork:migration
-- id: 0002_github_reference_indexes
-- engine: postgres
-- module: github
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_github_repository_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_github_oauth_pending_tenant_scope;
