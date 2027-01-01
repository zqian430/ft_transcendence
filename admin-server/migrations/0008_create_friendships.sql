-- friends and friend requests: one row per pair of users
CREATE TABLE friendships (
    requester_id  BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE, -- who sent the request
    addressee_id  BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE, -- who received it
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    accepted_at   TIMESTAMPTZ, -- NULL while the request waits for an answer
    PRIMARY KEY (requester_id, addressee_id),
    CHECK (requester_id <> addressee_id)
);

-- one row per pair, whoever asked first: Alice -> Bob forbids Bob -> Alice
CREATE UNIQUE INDEX friendships_pair_key
    ON friendships (least(requester_id, addressee_id), greatest(requester_id, addressee_id));

-- find the requests received by one user quickly (the primary key does it for the sent ones)
CREATE INDEX friendships_addressee_id_idx ON friendships (addressee_id);
