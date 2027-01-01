-- one row per logged-in browser; the cookie holds the token, the database only its hash
CREATE TABLE sessions (
    token_hash  BYTEA PRIMARY KEY,
    user_id     BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ NOT NULL
);

-- find all sessions of one user quickly (e.g. "log out everywhere")
CREATE INDEX sessions_user_id_idx ON sessions (user_id);