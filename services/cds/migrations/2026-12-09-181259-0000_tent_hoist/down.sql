ALTER TABLE cds.tent
DROP COLUMN IF EXISTS hoist;

-- To remove the room from additional 'CREATE TENT' permission
UPDATE cds.role
SET permissions = (permissions & 15) | (permissions >> 16 << 16) | ((permissions & ~15)::bit(16)::Integer >> 1);

UPDATE cds.permission
SET permissions = (permissions & 255) | (permissions >> 32 << 32) | ((permissions & ~255)::bit(32)::BigInt >> 2);