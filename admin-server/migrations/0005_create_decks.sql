-- decks saved by the players: a user can have several, each with 8 card names
CREATE TABLE decks (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id     BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    cards       TEXT[] NOT NULL CHECK (cardinality(cards) = 8),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- a user cannot have two decks with the same name ("Rush" and "rush" are the same)
CREATE UNIQUE INDEX decks_user_id_name_key ON decks (user_id, lower(name));