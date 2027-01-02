-- Runtime role binding: a configured desktop/server role cannot select another tenant
-- simply by setting the transaction GUC. Migration roles remain separately provisioned.
BEGIN;
SET LOCAL search_path = rahat, pg_catalog;
CREATE TABLE runtime_role_tenants (
    role_name name PRIMARY KEY,
    tenant_id uuid NOT NULL REFERENCES tenants(id)
);
REVOKE ALL ON runtime_role_tenants FROM PUBLIC;
CREATE FUNCTION runtime_tenant() RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path=pg_catalog,rahat
AS $$ SELECT tenant_id FROM rahat.runtime_role_tenants WHERE role_name=session_user $$;
REVOKE ALL ON FUNCTION runtime_tenant() FROM PUBLIC;
-- Runtime has only explicit EXECUTE grant on this function, never table access.
CREATE FUNCTION runtime_bound(requested_tenant uuid) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path=pg_catalog,rahat
AS $$ SELECT NOT EXISTS(SELECT 1 FROM rahat.runtime_role_tenants WHERE role_name=session_user)
       OR EXISTS(SELECT 1 FROM rahat.runtime_role_tenants WHERE role_name=session_user AND tenant_id=requested_tenant) $$;
-- This function is used by row policies; it reveals no tenant identifiers.
ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
CREATE POLICY runtime_boundary ON tenants AS RESTRICTIVE USING (rahat.runtime_bound(id)) WITH CHECK (rahat.runtime_bound(id));
DO $$
DECLARE n text;
BEGIN
  FOR n IN SELECT table_name FROM information_schema.columns WHERE table_schema='rahat' AND column_name='tenant_id' AND table_name<>'runtime_role_tenants'
  LOOP
    EXECUTE format('CREATE POLICY runtime_boundary ON %I AS RESTRICTIVE USING (rahat.runtime_bound(tenant_id)) WITH CHECK (rahat.runtime_bound(tenant_id))',n);
  END LOOP;
END $$;
INSERT INTO schema_versions(version) VALUES(5);
COMMIT;
