BEGIN;
SET LOCAL search_path = rahat, pg_catalog;
ALTER TABLE units ADD COLUMN legacy_kind text, ADD COLUMN legacy_state text, ADD COLUMN legacy_area text,
    ADD COLUMN legacy_owner text, ADD COLUMN legacy_resident text, ADD COLUMN legacy_phone text, ADD COLUMN legacy_username text;
ALTER TABLE people ADD COLUMN display_name text;
-- Start date is not present in the older records; do not fabricate it.
ALTER TABLE occupancy ALTER COLUMN starts_on DROP NOT NULL;
ALTER TABLE staff ADD COLUMN legacy_display text;
ALTER TABLE documents ADD COLUMN key_version integer CHECK(key_version>0), ADD COLUMN content_sha256 bytea;
ALTER TABLE activation_invites ADD COLUMN legacy_used boolean, ADD COLUMN legacy_revoked boolean;
ALTER TABLE cards ADD COLUMN category text NOT NULL DEFAULT 'resident' CHECK(category IN ('resident','admin'));
ALTER TABLE access_devices ADD COLUMN legacy_inventory text, ADD COLUMN legacy_details jsonb;
ALTER TABLE access_zones ADD COLUMN legacy_details jsonb;
INSERT INTO schema_versions(version) VALUES(4);
COMMIT;
