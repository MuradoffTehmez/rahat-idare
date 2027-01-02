-- Operational tables for versioned PostgreSQL migration. No real customer records.
BEGIN;
SET LOCAL search_path = rahat, pg_catalog;
CREATE TABLE staff_global_grants (
    tenant_id uuid NOT NULL, staff_id uuid NOT NULL, action text NOT NULL,
    PRIMARY KEY (tenant_id,staff_id,action),
    FOREIGN KEY (tenant_id,staff_id) REFERENCES staff(tenant_id,id)
);
CREATE TABLE registration_requests (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id uuid NOT NULL DEFAULT gen_random_uuid(),
    username text NOT NULL, first_name text NOT NULL, last_name text NOT NULL, father_name text,
    password_hash text NOT NULL, status text NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','approved','rejected','activated')),
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(tenant_id,id)
);
CREATE UNIQUE INDEX registration_username ON registration_requests(tenant_id,lower(username));
CREATE TABLE activation_invites (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), request_id uuid NOT NULL, issuer_id uuid NOT NULL,
    code_digest bytea NOT NULL, role text NOT NULL CHECK(role IN ('operator','reviewer')),
    grants jsonb NOT NULL DEFAULT '[]'::jsonb, job_title text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP, expires_at timestamptz NOT NULL,
    consumed_at timestamptz, revoked_at timestamptz,
    PRIMARY KEY(tenant_id,id), UNIQUE(tenant_id,code_digest),
    FOREIGN KEY(tenant_id,request_id) REFERENCES registration_requests(tenant_id,id),
    FOREIGN KEY(tenant_id,issuer_id) REFERENCES staff(tenant_id,id),
    CHECK(expires_at>created_at), CHECK(consumed_at IS NULL OR revoked_at IS NULL)
);
CREATE TABLE activation_limits (
    tenant_id uuid PRIMARY KEY REFERENCES tenants(id),
    failed_attempts integer NOT NULL DEFAULT 0 CHECK(failed_attempts>=0),
    window_start timestamptz, locked_until timestamptz
);
CREATE TABLE recovery_requests (
    tenant_id uuid NOT NULL, staff_id uuid NOT NULL, requested_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY(tenant_id,staff_id),
    FOREIGN KEY(tenant_id,staff_id) REFERENCES staff(tenant_id,id)
);
CREATE TABLE sessions (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), staff_id uuid NOT NULL,
    token_digest bytea NOT NULL, revision bigint NOT NULL, created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_activity timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP, expires_at timestamptz NOT NULL, revoked_at timestamptz,
    PRIMARY KEY(tenant_id,id), UNIQUE(tenant_id,token_digest),
    FOREIGN KEY(tenant_id,staff_id) REFERENCES staff(tenant_id,id), CHECK(expires_at>created_at)
);
CREATE TABLE rfid_intake (
    tenant_id uuid NOT NULL, complex_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    uid text NOT NULL, first_seen timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP, actor_id uuid,
    PRIMARY KEY(tenant_id,id), FOREIGN KEY(tenant_id,complex_id) REFERENCES complexes(tenant_id,id),
    FOREIGN KEY(tenant_id,actor_id) REFERENCES staff(tenant_id,id)
);
CREATE UNIQUE INDEX intake_uid ON rfid_intake(tenant_id,complex_id,lower(uid));
CREATE TABLE access_zones (
    tenant_id uuid NOT NULL, complex_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    name text NOT NULL, zone_kind text NOT NULL CHECK(zone_kind IN ('entrance','lift','parking','technical','other')),
    PRIMARY KEY(tenant_id,id), UNIQUE(tenant_id,complex_id,name),
    UNIQUE(tenant_id,complex_id,id), FOREIGN KEY(tenant_id,complex_id) REFERENCES complexes(tenant_id,id)
);
CREATE TABLE access_approvals (
    tenant_id uuid NOT NULL, unit_id uuid NOT NULL, expected jsonb NOT NULL,
    approved_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY(tenant_id,unit_id), FOREIGN KEY(tenant_id,unit_id) REFERENCES units(tenant_id,id)
);
CREATE TABLE unit_access_codes (
    tenant_id uuid NOT NULL, unit_id uuid NOT NULL, encrypted_value bytea NOT NULL, key_version integer NOT NULL CHECK(key_version>0),
    PRIMARY KEY(tenant_id,unit_id), FOREIGN KEY(tenant_id,unit_id) REFERENCES units(tenant_id,id)
);
CREATE TABLE initial_codes (
    tenant_id uuid NOT NULL, complex_id uuid NOT NULL, legacy_index bigint NOT NULL, legacy_identity text,
    encrypted_value bytea, key_version integer CHECK(key_version>0),
    PRIMARY KEY(tenant_id,complex_id,legacy_index), FOREIGN KEY(tenant_id,complex_id) REFERENCES complexes(tenant_id,id),
    CHECK((encrypted_value IS NULL)=(key_version IS NULL))
);
CREATE TABLE imported_snapshots (
    tenant_id uuid NOT NULL, complex_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    payload_encrypted bytea NOT NULL, key_version integer NOT NULL CHECK(key_version>0), imported_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY(tenant_id,id), FOREIGN KEY(tenant_id,complex_id) REFERENCES complexes(tenant_id,id)
);
CREATE TABLE integration_sources (
    tenant_id uuid NOT NULL, complex_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    source_kind text NOT NULL, display_name text NOT NULL, content_digest text, modified_at timestamptz,
    config_encrypted bytea, key_version integer CHECK(key_version>0),
    PRIMARY KEY(tenant_id,id), FOREIGN KEY(tenant_id,complex_id) REFERENCES complexes(tenant_id,id),
    CHECK((config_encrypted IS NULL)=(key_version IS NULL))
);
CREATE TABLE archive_policy (
    tenant_id uuid PRIMARY KEY REFERENCES tenants(id), interval_hours integer NOT NULL DEFAULT 0 CHECK(interval_hours IN (0,24,72,168)),
    last_success timestamptz
);
CREATE TABLE archive_runs (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id uuid NOT NULL DEFAULT gen_random_uuid(),
    started_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP, completed_at timestamptz,
    status text NOT NULL CHECK(status IN ('running','success','failed')), content_digest text,
    PRIMARY KEY(tenant_id,id)
);
CREATE TABLE migration_runs (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id uuid NOT NULL DEFAULT gen_random_uuid(),
    source_digest text NOT NULL, started_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at timestamptz, status text NOT NULL CHECK(status IN ('pending','verified','failed')),
    row_counts jsonb NOT NULL DEFAULT '{}'::jsonb, PRIMARY KEY(tenant_id,id),
    UNIQUE(tenant_id,source_digest)
);
CREATE TABLE registration_policy (
    tenant_id uuid PRIMARY KEY REFERENCES tenants(id), enrollment_enabled boolean NOT NULL DEFAULT false
);
ALTER TABLE audit ADD COLUMN legacy_actor text;
DO $$
DECLARE table_name text;
BEGIN
 FOREACH table_name IN ARRAY ARRAY['staff_global_grants','registration_requests','activation_invites','activation_limits','recovery_requests','sessions','rfid_intake','access_zones','access_approvals','unit_access_codes','initial_codes','imported_snapshots','integration_sources','archive_policy','archive_runs','migration_runs','registration_policy']
 LOOP
   EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY',table_name);
   EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY',table_name);
   EXECUTE format('CREATE POLICY tenant_boundary ON %I USING (tenant_id=rahat.tenant_scope()) WITH CHECK (tenant_id=rahat.tenant_scope())',table_name);
 END LOOP;
END $$;
INSERT INTO schema_versions(version) VALUES(2);
COMMIT;
