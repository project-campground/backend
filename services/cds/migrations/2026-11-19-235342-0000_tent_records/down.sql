-- From pg_dump, modified
CREATE TABLE IF NOT EXISTS cds.tent_message (
    id uuid NOT NULL,
    campsite character varying CONSTRAINT tent_message_campsiteid_not_null NOT NULL,
    tent uuid CONSTRAINT tent_message_tentid_not_null NOT NULL,
    content character varying NOT NULL,
    replying_to uuid[] CONSTRAINT tent_message_replyingto_not_null NOT NULL,
    created_by character varying CONSTRAINT tent_message_createdby_not_null NOT NULL,
    created_at timestamp without time zone CONSTRAINT tent_message_createdat_not_null NOT NULL,
    updated_at timestamp without time zone,
    components jsonb[] DEFAULT '{}'::jsonb[] NOT NULL,
    type smallint DEFAULT 0 NOT NULL
);

ALTER TABLE ONLY cds.tent_message
ADD CONSTRAINT tent_message_pkey
PRIMARY KEY (id);

CREATE INDEX tent_message_id_idx
ON cds.tent_message
USING btree (id);

CREATE INDEX tent_message_tent_id_idx
ON cds.tent_message
USING btree (tent);

ALTER TABLE ONLY cds.tent_message
ADD CONSTRAINT fk_tent
FOREIGN KEY (tent)
REFERENCES cds.tent(id)
ON DELETE CASCADE;

-- Try to recover tent messages from tent records
INSERT INTO cds.tent_message (id, campsite, tent, created_by, created_at, updated_at, content, components, type, replying_to)
SELECT
    gen_random_uuid(),
    campsite,
    tent,
    created_by,
    created_at,
    updated_at,
    COALESCE((value -> 'content')::Text, ''::Text),
    COALESCE(ARRAY(SELECT * FROM jsonb_array_elements(value -> 'components'))::JSONB[], '{}'::jsonb[]),
    COALESCE((value -> 'type')::smallint, 0::smallint),
    COALESCE(ARRAY(SELECT * FROM jsonb_array_elements_text(value -> 'replyingTo'))::UUID[], '{}'::UUID[])
FROM cds.tent_record
WHERE collection = E'\x01';

DROP TABLE IF EXISTS cds.tent_record;