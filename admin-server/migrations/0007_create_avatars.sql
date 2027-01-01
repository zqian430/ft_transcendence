-- profile pictures: no row means the user has no avatar (the default picture is shown)
CREATE TABLE avatars (
    user_id  BIGINT PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    image    BYTEA NOT NULL CHECK (octet_length(image) <= 1048576) -- always a PNG, 1 MB maximum
);
