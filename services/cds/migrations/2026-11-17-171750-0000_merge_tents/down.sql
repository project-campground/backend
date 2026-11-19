ALTER TABLE cds.tent
ADD COLUMN IF NOT EXISTS view_type smallint NOT NULL
DEFAULT 0;

ALTER TABLE cds.tent
RENAME COLUMN parent
TO category;

-- From PG_DUMP
CREATE TABLE cds.tent_category (
    id uuid NOT NULL,
    campsite character varying CONSTRAINT tent_category_campsiteid_not_null NOT NULL,
    bonfire character varying CONSTRAINT tent_category_bonfireid_not_null NOT NULL,
    name character varying NOT NULL,
    description character varying NOT NULL,
    priority integer NOT NULL,
    created_by character varying CONSTRAINT tent_category_createdby_not_null NOT NULL,
    created_at timestamp without time zone CONSTRAINT tent_category_createdat_not_null NOT NULL,
    updated_by character varying CONSTRAINT tent_category_updatedby_not_null NOT NULL,
    updated_at timestamp without time zone CONSTRAINT tent_category_updatedat_not_null NOT NULL
);

ALTER TABLE ONLY cds.tent_category
    ADD CONSTRAINT tent_category_pkey PRIMARY KEY (id);

CREATE INDEX tent_category_id_idx ON cds.tent_category USING btree (id);

ALTER TABLE ONLY cds.tent_category
    ADD CONSTRAINT fk_campsite FOREIGN KEY (campsite) REFERENCES cds.campsite(id) ON DELETE CASCADE;
-- End from PG_DUMP

INSERT INTO cds.tent_category (id, campsite, bonfire, name, description, priority, created_by, created_at, updated_by, updated_at)
SELECT id, campsite, bonfire, name, description, priority, created_by, created_at, updated_by, updated_at
FROM cds.tent
WHERE type = E'\x01';

-- Permission changes
ALTER TABLE cds.permission
ADD COLUMN IF NOT EXISTS category uuid;

ALTER TABLE cds.permission
ADD CONSTRAINT fk_category
FOREIGN KEY (category)
REFERENCES cds.tent_category (id);

UPDATE cds.permission
SET category = tent, tent = NULL
WHERE tent IN (SELECT id FROM cds.tent_category);

-- Last tent changes
DELETE FROM cds.tent
WHERE type = E'\x01';

ALTER TABLE cds.tent
ALTER COLUMN type
TYPE smallint
USING 0;

-- Additional stuff
ALTER TABLE cds.tent
DROP CONSTRAINT IF EXISTS fk_parent_tent;

ALTER TABLE cds.tent
DROP CONSTRAINT IF EXISTS fk_parent_bonfire;

ALTER TABLE cds.tent
DROP CONSTRAINT IF EXISTS uq_bonfire;
