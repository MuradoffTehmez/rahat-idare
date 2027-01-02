-- Legacy migration bridge. Preserve unknown/unassigned codes; property identity is the stable ID and address.
BEGIN;
SET LOCAL search_path = rahat, pg_catalog;
DROP INDEX units_code_per_complex;
ALTER TABLE units ALTER COLUMN code DROP NOT NULL;
ALTER TABLE units ADD COLUMN legacy_code text;
CREATE INDEX units_code_lookup ON units(tenant_id,complex_id,lower(code)) WHERE code IS NOT NULL;
-- Documents may be linked to an account whose original unit is not yet resolved.
ALTER TABLE documents ALTER COLUMN unit_id DROP NOT NULL;
ALTER TABLE documents ADD COLUMN legacy_index bigint;
ALTER TABLE documents ADD COLUMN complex_id uuid;
ALTER TABLE documents ADD FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id);
ALTER TABLE documents ADD FOREIGN KEY (tenant_id,complex_id,unit_id) REFERENCES units(tenant_id,complex_id,id);
CREATE UNIQUE INDEX documents_legacy_index ON documents(tenant_id,complex_id,legacy_index) WHERE legacy_index IS NOT NULL;
-- Exact typed row staging is encrypted and separate from the operational tables.
-- Import status remains pending until ALL domain mappings and application tests pass.
CREATE TABLE legacy_tables (
    tenant_id uuid NOT NULL, migration_id uuid NOT NULL, table_name text NOT NULL,
    columns_json text NOT NULL, row_count bigint NOT NULL CHECK(row_count>=0),
    PRIMARY KEY(tenant_id,migration_id,table_name),
    FOREIGN KEY(tenant_id,migration_id) REFERENCES migration_runs(tenant_id,id)
);
CREATE TABLE legacy_rows (
    tenant_id uuid NOT NULL, migration_id uuid NOT NULL, table_name text NOT NULL,
    source_rowid bigint NOT NULL, nonce bytea NOT NULL CHECK(octet_length(nonce)=12),
    encrypted_row bytea NOT NULL CHECK(octet_length(encrypted_row)>=16),
    PRIMARY KEY(tenant_id,migration_id,table_name,source_rowid),
    FOREIGN KEY(tenant_id,migration_id,table_name) REFERENCES legacy_tables(tenant_id,migration_id,table_name)
);
ALTER TABLE legacy_tables ENABLE ROW LEVEL SECURITY;
ALTER TABLE legacy_tables FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_boundary ON legacy_tables USING (tenant_id=rahat.tenant_scope()) WITH CHECK (tenant_id=rahat.tenant_scope());
ALTER TABLE legacy_rows ENABLE ROW LEVEL SECURITY;
ALTER TABLE legacy_rows FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_boundary ON legacy_rows USING (tenant_id=rahat.tenant_scope()) WITH CHECK (tenant_id=rahat.tenant_scope());
INSERT INTO schema_versions(version) VALUES(3);
COMMIT;
