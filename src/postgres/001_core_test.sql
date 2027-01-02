-- Synthetic PostgreSQL boundary test, run only against a disposable database.
\set ON_ERROR_STOP on
CREATE ROLE rahat_test_runtime NOLOGIN NOSUPERUSER NOBYPASSRLS;
GRANT USAGE ON SCHEMA rahat TO rahat_test_runtime;
GRANT SELECT,INSERT,UPDATE,DELETE ON ALL TABLES IN SCHEMA rahat TO rahat_test_runtime;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA rahat TO rahat_test_runtime;
INSERT INTO rahat.tenants(id,name) VALUES
 ('10000000-0000-0000-0000-000000000001','Synthetic Tenant A'),
 ('20000000-0000-0000-0000-000000000001','Synthetic Tenant B');
INSERT INTO rahat.organizations(tenant_id,id,name,code) VALUES
 ('10000000-0000-0000-0000-000000000001','10000000-0000-0000-0000-000000000002','Synthetic Org A','A'),
 ('20000000-0000-0000-0000-000000000001','20000000-0000-0000-0000-000000000002','Synthetic Org B','B');
INSERT INTO rahat.complexes(tenant_id,id,organization_id,code,name) VALUES
 ('10000000-0000-0000-0000-000000000001','10000000-0000-0000-0000-000000000003','10000000-0000-0000-0000-000000000002','A1','Synthetic Complex A1'),
 ('10000000-0000-0000-0000-000000000001','10000000-0000-0000-0000-000000000004','10000000-0000-0000-0000-000000000002','A2','Synthetic Complex A2'),
 ('20000000-0000-0000-0000-000000000001','20000000-0000-0000-0000-000000000003','20000000-0000-0000-0000-000000000002','B1','Synthetic Complex B1');
SET ROLE rahat_test_runtime;
BEGIN;
SELECT set_config('rahat.tenant_id','10000000-0000-0000-0000-000000000001',true);
DO $$
BEGIN
  IF (SELECT count(*) FROM rahat.tenants) <> 1 OR (SELECT count(*) FROM rahat.complexes) <> 2 THEN
    RAISE EXCEPTION 'Tenant A boundary broken';
  END IF;
  BEGIN
    INSERT INTO rahat.organizations(tenant_id,name,code)
      VALUES ('20000000-0000-0000-0000-000000000001','Cross tenant','INVALID');
    RAISE EXCEPTION 'Cross tenant write allowed';
  EXCEPTION WHEN insufficient_privilege THEN NULL;
  END;
  BEGIN
    INSERT INTO rahat.complexes(tenant_id,organization_id,name,code)
      VALUES ('10000000-0000-0000-0000-000000000001','20000000-0000-0000-0000-000000000002','Cross tenant','INVALID');
    RAISE EXCEPTION 'Cross tenant reference allowed';
  EXCEPTION WHEN foreign_key_violation THEN NULL;
  END;
END $$;
COMMIT;
DO $$ BEGIN IF (SELECT count(*) FROM rahat.complexes)<>0 THEN RAISE EXCEPTION 'Missing tenant context must deny'; END IF; END $$;
BEGIN;
SELECT set_config('rahat.tenant_id','20000000-0000-0000-0000-000000000001',true);
DO $$ BEGIN IF (SELECT count(*) FROM rahat.complexes)<>1 THEN RAISE EXCEPTION 'Tenant B boundary broken'; END IF; END $$;
ROLLBACK;
RESET ROLE;
SELECT 'PostgreSQL tenant isolation, cross-reference integrity and transaction scope passed' AS result;
