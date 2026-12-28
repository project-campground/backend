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
ALTER TABLE cds.tent
ALTER COLUMN key TYPE uuid
USING key::Uuid;

ALTER TABLE cds.tent
RENAME COLUMN key TO id;

ALTER TABLE cds.tent
ALTER COLUMN parent TYPE uuid
USING parent::Uuid;

-- Outside tent
ALTER TABLE cds.permission
ALTER COLUMN tent TYPE uuid
USING tent::Uuid;

ALTER TABLE cds.tent_record
ALTER COLUMN tent TYPE uuid
USING tent::Uuid;

---- Re-add constraints
-- Fix primary key
ALTER TABLE cds.tent
DROP CONSTRAINT tent_pkey;

ALTER TABLE cds.tent
ADD CONSTRAINT tent_pkey PRIMARY KEY (id);

-- Table constraints
ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_tent FOREIGN KEY (id) REFERENCES cds.tent(id)
ON DELETE CASCADE;

-- Inherit parent's bonfire
ALTER TABLE cds.tent
ADD CONSTRAINT uq_bonfire UNIQUE (bonfire, id);

ALTER TABLE cds.tent
ADD CONSTRAINT fk_parent_bonfire FOREIGN KEY (bonfire, parent) REFERENCES cds.tent(bonfire, id)
ON UPDATE CASCADE;

-- Other constraints
ALTER TABLE cds.permission
ADD CONSTRAINT fk_tent FOREIGN KEY (tent) REFERENCES cds.tent(id)
ON DELETE CASCADE;

ALTER TABLE cds.tent_record
ADD CONSTRAINT fk_tent FOREIGN KEY (tent) REFERENCES cds.tent(id)
ON DELETE CASCADE;