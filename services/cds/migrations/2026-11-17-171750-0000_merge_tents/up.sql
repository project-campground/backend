-- Tent changes
ALTER TABLE cds.tent
DROP COLUMN IF EXISTS view_type;

ALTER TABLE cds.tent
RENAME COLUMN category
TO parent;

-- \x02 is less to store and going to be very commonly used value
-- We will transform it in CDS
ALTER TABLE cds.tent
ALTER COLUMN type
TYPE character varying
USING E'\x02';

-- Merge tent category into tent
INSERT INTO cds.tent (id, campsite, bonfire, parent, name, type, description, priority, created_by, created_at, updated_by, updated_at)
SELECT id, campsite, bonfire, NULL, name, E'\x01', description, priority, created_by, created_at, updated_by, updated_at
FROM cds.tent_category;

UPDATE cds.permission
SET tent = category, category = NULL
WHERE category IS NOT NULL;

ALTER TABLE cds.permission
DROP CONSTRAINT fk_category;

ALTER TABLE cds.permission
DROP COLUMN IF EXISTS category;

-- Finally drop category
DROP TABLE cds.tent_category;

-- Automatically delete tents below. Primarily for threads in the future
ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_tent
FOREIGN KEY (parent)
REFERENCES cds.tent (id)
ON DELETE CASCADE;

-- Cascade moving from one bonfire to another in database
ALTER TABLE cds.tent
ADD CONSTRAINT uq_bonfire
UNIQUE (id, bonfire);

ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_bonfire
FOREIGN KEY (parent, bonfire)
REFERENCES cds.tent (id, bonfire)
ON UPDATE CASCADE;