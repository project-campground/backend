---- Allow changing types and constraints
-- Tent constraints
ALTER TABLE cds.tent
DROP CONSTRAINT fk_parent_bonfire;

ALTER TABLE cds.tent
DROP CONSTRAINT uq_bonfire;

ALTER TABLE cds.tent
DROP CONSTRAINT fk_parent_tent;

-- Other constraints
ALTER TABLE cds.permission
DROP CONSTRAINT fk_tent;

ALTER TABLE cds.tent_record
DROP CONSTRAINT fk_tent;

---- Change types
-- Tent
ALTER TABLE cds.tent
ALTER COLUMN id TYPE character varying
USING id::Text;

ALTER TABLE cds.tent
RENAME COLUMN id TO key;

ALTER TABLE cds.tent
ALTER COLUMN parent TYPE character varying
USING parent::Text;

-- Outside tent
ALTER TABLE cds.permission
ALTER COLUMN tent TYPE character varying
USING tent::Text;

ALTER TABLE cds.tent_record
ALTER COLUMN tent TYPE character varying
USING tent::Text;

---- Re-add constraints
-- Fix primary key
ALTER TABLE cds.tent
DROP CONSTRAINT tent_pkey;

ALTER TABLE cds.tent
ADD CONSTRAINT tent_pkey PRIMARY KEY (campsite, key);

-- Tent constraints
ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_tent FOREIGN KEY (campsite, parent) REFERENCES cds.tent(campsite, key)
ON DELETE CASCADE;

-- Inherit parent's bonfire
ALTER TABLE cds.tent
ADD CONSTRAINT uq_bonfire UNIQUE (campsite, bonfire, key);

ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_bonfire FOREIGN KEY (campsite, bonfire, parent) REFERENCES cds.tent(campsite, bonfire, key)
ON UPDATE CASCADE;

-- Other constraints
ALTER TABLE cds.permission
ADD CONSTRAINT fk_tent FOREIGN KEY (campsite, tent) REFERENCES cds.tent(campsite, key)
ON DELETE CASCADE;

ALTER TABLE cds.tent_record
ADD CONSTRAINT fk_tent FOREIGN KEY (campsite, tent) REFERENCES cds.tent(campsite, key)
ON DELETE CASCADE;
