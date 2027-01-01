-- when the player proved that the email is theirs (link opened, or Google login); NULL if never
ALTER TABLE users ADD COLUMN email_verified_at TIMESTAMPTZ;

-- Google has already checked the email of these accounts
UPDATE users SET email_verified_at = now() WHERE google_sub IS NOT NULL;

-- true: login is refused while email_verified_at is NULL.
-- Accounts created before this migration get false, they can still log in; new ones get true
ALTER TABLE users ADD COLUMN must_verify_email BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE users ALTER COLUMN must_verify_email SET DEFAULT true;

-- one-time links sent by email; the email holds the token, the database only its hash
CREATE TABLE email_links (
    token_hash  BYTEA PRIMARY KEY,
    user_id     BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose     TEXT NOT NULL CHECK (purpose IN ('verify_email', 'reset_password')),
    expires_at  TIMESTAMPTZ NOT NULL,
    UNIQUE (user_id, purpose) -- a new link replaces the previous one
);
