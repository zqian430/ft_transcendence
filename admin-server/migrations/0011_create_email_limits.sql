-- how many emails an account received lately, so nobody can flood its inbox:
-- one row per account and kind of email, the rule is in admin-server/src/email_links.rs
CREATE TABLE email_limits (
    user_id       BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose       TEXT NOT NULL CHECK (purpose IN ('verify_email', 'reset_password')),
    hour_start    TIMESTAMPTZ NOT NULL DEFAULT now(), -- when the current hour of counting began
    sent          INTEGER NOT NULL DEFAULT 1,         -- emails sent since hour_start
    last_sent_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, purpose)
);
