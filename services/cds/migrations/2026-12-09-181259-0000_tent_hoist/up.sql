ALTER TABLE cds.tent
ADD COLUMN IF NOT EXISTS hoist boolean NOT NULL
DEFAULT true;

-- To add a room for 'CREATE TENT' permission
UPDATE cds.role
-- 1..4 bytes are unaffected, 17..32 bytes are also unaffected, but 5..16 are
-- bit(16) can be replaced with & ((1 << 16) - 1), but it's shorter
SET permissions = (permissions & 15) | (permissions >> 16 << 16) | ((permissions & ~31)::bit(16)::Integer << 1);

UPDATE cds.permission
-- Just double of the previous, since the flags are 2-bit wide
SET permissions = (permissions & 255) | (permissions >> 32 << 32) | ((permissions & ~255)::bit(32)::BigInt << 2);