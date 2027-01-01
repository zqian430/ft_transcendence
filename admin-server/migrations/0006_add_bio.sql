-- short text the user writes on their profile page; empty until they write one
ALTER TABLE users ADD COLUMN bio TEXT NOT NULL DEFAULT '';
