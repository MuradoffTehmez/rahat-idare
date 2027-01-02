-- PostgreSQL 18 foundation for Rahat Idare. Apply only in a new, isolated database.
-- The migration owner and application role are separate; application role has no BYPASSRLS.
BEGIN;
CREATE SCHEMA rahat;
SET LOCAL search_path = rahat, pg_catalog;

CREATE TABLE schema_versions (
    version integer PRIMARY KEY,
    applied_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE FUNCTION tenant_scope() RETURNS uuid LANGUAGE sql STABLE AS $$
    SELECT NULLIF(current_setting('rahat.tenant_id', true), '')::uuid
$$;

CREATE TABLE tenants (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL CHECK (length(trim(name)) > 0),
    legal_name text, registration_number text, website text,
    phone_short text, phone_office text, logo bytea,
    active boolean NOT NULL DEFAULT true,
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE organizations (
    tenant_id uuid NOT NULL REFERENCES tenants(id),
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    name text NOT NULL CHECK (length(trim(name)) > 0),
    code text NOT NULL CHECK (length(trim(code)) > 0),
    legal_name text, registration_number text, address text,
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,code)
);
CREATE TABLE complexes (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    organization_id uuid NOT NULL, code text NOT NULL CHECK (length(trim(code)) > 0),
    name text NOT NULL CHECK (length(trim(name)) > 0), address text, website text, logo bytea,
    construction_status text NOT NULL DEFAULT 'planned'
        CHECK (construction_status IN ('planned','under_construction','completed')),
    sales_status text NOT NULL DEFAULT 'not_started'
        CHECK (sales_status IN ('not_started','selling','sold')),
    operation_status text NOT NULL DEFAULT 'not_started'
        CHECK (operation_status IN ('not_started','active','archived')),
    code_template text NOT NULL DEFAULT '{entrance}-{floor}-{unit}',
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,code),
    FOREIGN KEY (tenant_id,organization_id) REFERENCES organizations(tenant_id,id)
);
CREATE TABLE buildings (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), complex_id uuid NOT NULL,
    code text NOT NULL CHECK (length(trim(code)) > 0), name text NOT NULL,
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,complex_id,id),
    UNIQUE (tenant_id,complex_id,code),
    FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id)
);
CREATE TABLE entrances (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    complex_id uuid NOT NULL, building_id uuid NOT NULL,
    code text NOT NULL CHECK (length(trim(code)) > 0), name text NOT NULL,
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,complex_id,id),
    UNIQUE (tenant_id,building_id,code),
    FOREIGN KEY (tenant_id,complex_id,building_id) REFERENCES buildings(tenant_id,complex_id,id)
);
CREATE TABLE floors (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    complex_id uuid NOT NULL, entrance_id uuid NOT NULL, level integer NOT NULL,
    label text NOT NULL CHECK (length(trim(label)) > 0),
    kind text NOT NULL CHECK (kind IN ('residential','commercial','mixed','parking','technical','other')),
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,complex_id,id),
    UNIQUE (tenant_id,entrance_id,level),
    FOREIGN KEY (tenant_id,complex_id,entrance_id) REFERENCES entrances(tenant_id,complex_id,id)
);
CREATE TABLE units (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    complex_id uuid NOT NULL, floor_id uuid NOT NULL,
    number text NOT NULL CHECK (length(trim(number)) > 0),
    code text NOT NULL CHECK (length(trim(code)) > 0),
    kind text NOT NULL CHECK (kind IN ('apartment','office','shop','storage','parking','technical','other')),
    area_m2 numeric(12,2) CHECK (area_m2 >= 0),
    rooms integer CHECK (rooms >= 0),
    status text NOT NULL DEFAULT 'available' CHECK (status IN ('available','occupied','sold','inactive')),
    legacy_id text, PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,complex_id,id),
    UNIQUE (tenant_id,floor_id,number),
    FOREIGN KEY (tenant_id,complex_id,floor_id) REFERENCES floors(tenant_id,complex_id,id)
);
CREATE UNIQUE INDEX units_code_per_complex ON units(tenant_id,complex_id,lower(code));
CREATE UNIQUE INDEX units_legacy_id ON units(tenant_id,legacy_id) WHERE legacy_id IS NOT NULL;
CREATE TABLE people (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id uuid NOT NULL DEFAULT gen_random_uuid(),
    first_name text NOT NULL, last_name text NOT NULL, father_name text,
    phone text, email text, PRIMARY KEY (tenant_id,id)
);
CREATE TABLE occupancy (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(),
    unit_id uuid NOT NULL, person_id uuid NOT NULL,
    relationship text NOT NULL CHECK (relationship IN ('owner','resident','tenant','family','other')),
    starts_on date NOT NULL, ends_on date CHECK (ends_on IS NULL OR ends_on >= starts_on),
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,unit_id) REFERENCES units(tenant_id,id),
    FOREIGN KEY (tenant_id,person_id) REFERENCES people(tenant_id,id)
);
CREATE TABLE staff (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id uuid NOT NULL DEFAULT gen_random_uuid(),
    username text NOT NULL CHECK (length(trim(username)) > 0),
    password_hash text NOT NULL, role text NOT NULL CHECK (role IN ('admin','operator','reviewer')),
    first_name text, last_name text, father_name text, job_title text, avatar bytea,
    active_status smallint NOT NULL DEFAULT 1 CHECK (active_status IN (0,1,2)),
    session_hours integer NOT NULL DEFAULT 24 CHECK (session_hours IN (1,8,12,24,48,72,168)),
    revision bigint NOT NULL DEFAULT 0, created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_login timestamptz, PRIMARY KEY (tenant_id,id)
);
CREATE UNIQUE INDEX staff_username ON staff(tenant_id,lower(username));
CREATE TABLE staff_complex_grants (
    tenant_id uuid NOT NULL, staff_id uuid NOT NULL, complex_id uuid NOT NULL, action text NOT NULL,
    PRIMARY KEY (tenant_id,staff_id,complex_id,action),
    FOREIGN KEY (tenant_id,staff_id) REFERENCES staff(tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id)
);
CREATE TABLE access_devices (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), complex_id uuid NOT NULL,
    entrance_id uuid, name text NOT NULL, model text, vendor text, address inet, mac macaddr,
    protocol text, location text, status text NOT NULL DEFAULT 'unknown',
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id,entrance_id) REFERENCES entrances(tenant_id,complex_id,id)
);
CREATE TABLE cards (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), complex_id uuid NOT NULL,
    unit_id uuid, uid text NOT NULL CHECK (length(trim(uid)) > 0), slot integer CHECK (slot > 0),
    permission text, status text NOT NULL DEFAULT 'active' CHECK (status IN ('active','inactive','blocked')),
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id,unit_id) REFERENCES units(tenant_id,complex_id,id),
    UNIQUE (tenant_id,unit_id,slot)
);
CREATE UNIQUE INDEX cards_uid_per_tenant ON cards(tenant_id,lower(uid));
CREATE TABLE services (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), unit_id uuid NOT NULL,
    title text NOT NULL, fee_cents bigint NOT NULL CHECK (fee_cents > 0),
    starts_on date NOT NULL, ends_on date CHECK (ends_on IS NULL OR ends_on >= starts_on),
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,unit_id) REFERENCES units(tenant_id,id)
);
CREATE TABLE bills (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), service_id uuid NOT NULL,
    period date NOT NULL CHECK (extract(day FROM period)=1),
    issued_on date NOT NULL, due_on date NOT NULL CHECK (due_on>=issued_on),
    total_cents bigint NOT NULL CHECK (total_cents>0),
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,service_id,period),
    FOREIGN KEY (tenant_id,service_id) REFERENCES services(tenant_id,id)
);
CREATE TABLE payments (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), unit_id uuid NOT NULL,
    actor_id uuid, payer text NOT NULL, amount_cents bigint NOT NULL CHECK (amount_cents>0),
    paid_on date NOT NULL, method text NOT NULL, reference text NOT NULL,
    note text, reversal_reason text, recorded_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tenant_id,id), UNIQUE (tenant_id,reference),
    FOREIGN KEY (tenant_id,unit_id) REFERENCES units(tenant_id,id),
    FOREIGN KEY (tenant_id,actor_id) REFERENCES staff(tenant_id,id)
);
CREATE TABLE allocations (
    tenant_id uuid NOT NULL, payment_id uuid NOT NULL, bill_id uuid NOT NULL,
    amount_cents bigint NOT NULL CHECK (amount_cents>0),
    PRIMARY KEY (tenant_id,payment_id,bill_id),
    FOREIGN KEY (tenant_id,payment_id) REFERENCES payments(tenant_id,id),
    FOREIGN KEY (tenant_id,bill_id) REFERENCES bills(tenant_id,id)
);
CREATE TABLE documents (
    tenant_id uuid NOT NULL, id uuid NOT NULL DEFAULT gen_random_uuid(), unit_id uuid NOT NULL,
    title text NOT NULL, media_type text NOT NULL, encrypted_body bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,unit_id) REFERENCES units(tenant_id,id)
);
CREATE TABLE audit (
    tenant_id uuid NOT NULL REFERENCES tenants(id), id bigint GENERATED ALWAYS AS IDENTITY,
    complex_id uuid, actor_id uuid, action text NOT NULL, detail text,
    occurred_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tenant_id,id),
    FOREIGN KEY (tenant_id,actor_id) REFERENCES staff(tenant_id,id),
    FOREIGN KEY (tenant_id,complex_id) REFERENCES complexes(tenant_id,id)
);
-- Deny tenant access by default. The trusted API binds the authenticated tenant
-- in every transaction using a parameterized set_config(..., true) call.
ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_boundary ON tenants USING (id=tenant_scope()) WITH CHECK (id=tenant_scope());
DO $$
DECLARE table_name text;
BEGIN
  FOREACH table_name IN ARRAY ARRAY['organizations','complexes','buildings','entrances','floors','units','people','occupancy','staff','staff_complex_grants','access_devices','cards','services','bills','payments','allocations','documents','audit']
  LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY',table_name);
    EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY',table_name);
    EXECUTE format('CREATE POLICY tenant_boundary ON %I USING (tenant_id=rahat.tenant_scope()) WITH CHECK (tenant_id=rahat.tenant_scope())',table_name);
  END LOOP;
END $$;
INSERT INTO schema_versions(version) VALUES(1);
COMMIT;
