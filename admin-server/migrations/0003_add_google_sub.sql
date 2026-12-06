-- Google login: Google's permanent user id ("sub"); NULL for accounts without Google
ALTER TABLE users ADD COLUMN google_sub TEXT UNIQUE;