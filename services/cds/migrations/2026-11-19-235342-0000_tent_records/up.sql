-- Too much to migrate from tent messages to tent records, so might as well just create new table instead
CREATE TABLE IF NOT EXISTS cds.tent_record (
    tent uuid NOT NULL,
    campsite character varying NOT NULL,
    "key" character varying NOT NULL,
    collection character varying NOT NULL,
    created_by character varying NOT NULL,
    created_at timestamp without time zone NOT NULL,
    updated_at timestamp without time zone,
    value jsonb NOT NULL,
    PRIMARY KEY (tent, "key", collection)
);

ALTER TABLE ONLY cds.tent_record
ADD CONSTRAINT fk_tent
FOREIGN KEY (tent)
REFERENCES cds.tent(id)
ON DELETE CASCADE;

ALTER TABLE ONLY cds.tent_record
ADD CONSTRAINT fk_campsite
FOREIGN KEY (campsite)
REFERENCES cds.campsite(id)
ON DELETE CASCADE;

-- System messages might have to be done differently. Either by a bot or something else
INSERT INTO cds.tent_record (tent, campsite, "key", collection, created_by, created_at, updated_at, value)
SELECT
    tent,
    campsite,
    id::Text,
    E'\x01',
    created_by,
    created_at,
    updated_at,
    jsonb_build_object('type', type, 'content', content, 'replyingTo', replying_to, 'components', components)
FROM cds.tent_message;

DROP TABLE cds.tent_message;