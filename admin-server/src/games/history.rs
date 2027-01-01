//! past games of a player
use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::session::CurrentUser;
use crate::error::ApiError;

/// a game as the database gives it, seen from the player whose history we read
#[derive(sqlx::FromRow)]
struct GameRow {
    id: Uuid,
    ended_at: String,
    duration_seconds: i32,
    nb_teams: i32,
    team: i32,
    rank: i32,
}

#[derive(sqlx::FromRow)]
struct PlayerRow {
    game_id: Uuid,
    user_id: i64,
    username: String,
    team: i32,
    rank: i32,
}

/// what the page receives for each game
#[derive(Serialize)]
pub struct PastGame {
    id: Uuid,
    ended_at: String, // UTC, like 2026-12-26T22:43:38Z: the browser shows it in local time
    duration_seconds: i32,
    nb_teams: i32,
    rank: i32, // 1: won
    teammates: Vec<Player>,
    opponents: Vec<Player>, // the best first
}

#[derive(Serialize)]
struct Player {
    id: i64,
    username: String,
    rank: i32,
}

/// GET /api/users/{id}/games: the last 50 games of any user, the most recent first.
/// For logged-in users only, like the profile. An unknown user has an empty list
pub async fn list(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    _: CurrentUser,
) -> Result<Json<Vec<PastGame>>, ApiError> {
    let games = sqlx::query_as::<_, GameRow>(
        "SELECT games.id, duration_seconds, nb_teams, team, rank, \
             to_char(ended_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS ended_at \
         FROM game_players JOIN games ON games.id = game_players.game_id \
         WHERE user_id = $1 ORDER BY games.ended_at DESC, games.id LIMIT 50",
    )
    .bind(id)
    .fetch_all(&pool)
    .await?;

    // the other players of all these games in one query, not one query per game
    let ids: Vec<Uuid> = games.iter().map(|game| game.id).collect();
    let players = sqlx::query_as::<_, PlayerRow>(
        "SELECT game_id, user_id, username, team, rank \
         FROM game_players JOIN users ON users.id = game_players.user_id \
         WHERE game_id = ANY($1) AND user_id <> $2 ORDER BY rank, team, user_id",
    )
    .bind(ids)
    .bind(id)
    .fetch_all(&pool)
    .await?;

    let mut history: Vec<PastGame> = Vec::new();
    for game in games {
        let mut teammates = Vec::new();
        let mut opponents = Vec::new();
        for player in players.iter().filter(|player| player.game_id == game.id) {
            let side = if player.team == game.team { &mut teammates } else { &mut opponents };
            side.push(Player {
                id: player.user_id,
                username: player.username.clone(),
                rank: player.rank,
            });
        }
        history.push(PastGame {
            id: game.id,
            ended_at: game.ended_at,
            duration_seconds: game.duration_seconds,
            nb_teams: game.nb_teams,
            rank: game.rank,
            teammates,
            opponents,
        });
    }
    Ok(Json(history))
}
