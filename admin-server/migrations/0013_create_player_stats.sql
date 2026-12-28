-- statistics of every user. A view is a saved query: nothing is stored, it counts the games each time it is read
CREATE VIEW player_stats AS
SELECT counted.*, 1 + xp / 500 AS level -- whole division: level 1 from 0 to 499 XP, level 2 from 500...
FROM (
    SELECT
        users.id AS user_id,
        users.username,
        count(game_players.rank) AS games,
        count(*) FILTER (WHERE game_players.rank = 1) AS wins,
        -- time over: nobody has rank 1, so everyone lost
        count(*) FILTER (WHERE game_players.rank > 1) AS losses,
        count(*) FILTER (WHERE game_players.rank = 1) * 100
            + count(*) FILTER (WHERE game_players.rank > 1) * 25 AS xp
    -- LEFT JOIN keeps the users who never played, with zeros
    FROM users LEFT JOIN game_players ON game_players.user_id = users.id
    GROUP BY users.id
) AS counted;
