-- the finished games, sent by game-server. A game that crashed is not saved
CREATE TABLE games (
    id                UUID PRIMARY KEY, -- chosen by game-server: sent twice, the game is saved once
    nb_teams          INTEGER NOT NULL CHECK (nb_teams >= 2),
    team_size         INTEGER NOT NULL CHECK (team_size >= 1), -- 1: everyone for themselves, 2: teams of two
    duration_seconds  INTEGER NOT NULL CHECK (duration_seconds >= 0),
    ended_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- the players of these games: one row per player and per game.
-- No ON DELETE for the user: a deleted account becomes anonymous but keeps its row in users,
-- so the other players keep their results
CREATE TABLE game_players (
    game_id  UUID NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    user_id  BIGINT NOT NULL REFERENCES users (id),
    team     INTEGER NOT NULL CHECK (team >= 1),
    -- teams still playing just before this one lost, itself included. 1: this team won.
    -- Time over: the teams still playing all lose with the same rank, and nobody has 1
    rank     INTEGER NOT NULL CHECK (rank >= 1),
    PRIMARY KEY (game_id, user_id)
);

-- find the games of one player quickly (the primary key does it for the players of one game)
CREATE INDEX game_players_user_id_idx ON game_players (user_id);
