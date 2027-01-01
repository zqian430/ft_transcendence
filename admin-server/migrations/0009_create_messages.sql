-- a friendship gets its own id: it is also the conversation of the two friends.
-- The rows that already exist receive an id too
ALTER TABLE friendships ADD COLUMN id BIGINT GENERATED ALWAYS AS IDENTITY UNIQUE;

-- private messages between two friends
CREATE TABLE messages (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- no longer friends, or an account deleted: the conversation disappears for both
    friendship_id  BIGINT NOT NULL REFERENCES friendships (id) ON DELETE CASCADE,
    sender_id      BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE, -- the other friend receives it
    text           TEXT NOT NULL CHECK (char_length(text) BETWEEN 1 AND 500),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    read_at        TIMESTAMPTZ -- NULL until the other friend has read it
);

-- read the last messages of one conversation quickly
CREATE INDEX messages_friendship_id_id_idx ON messages (friendship_id, id);
