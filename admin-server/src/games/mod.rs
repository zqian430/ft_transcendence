//! results of the finished games, sent by game-server through the internal channel (internal.rs).
//! Statistics and history are computed from these rows when someone reads them, never stored
pub mod achievements;
pub mod history;
pub mod stats;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::PgPool;
use std::collections::HashSet;
use uuid::Uuid;

use crate::error::{ApiError, error};

/// body of POST /internal/games
#[derive(Deserialize)]
pub struct GameResult {
    id: Uuid,
    duration_seconds: i32,
    teams: Vec<TeamResult>,
}

#[derive(Deserialize)]
struct TeamResult {
    rank: i32, // see migration 0012
    players: Vec<i64>, // account ids
}

/// checks what the database cannot check by itself; the error is the message to send back
fn check(game: &GameResult) -> Result<(), &'static str> {
    if game.duration_seconds < 0 {
        return Err("duration_seconds: cannot be negative");
    }
    if game.teams.len() < 2 {
        return Err("teams: at least 2");
    }
    let team_size = game.teams[0].players.len();
    if team_size == 0 || game.teams.iter().any(|team| team.players.len() != team_size) {
        return Err("players: every team has the same number of players, at least 1");
    }
    let mut seen = HashSet::new();
    // insert() returns false if the player was already in the set
    if !game.teams.iter().flat_map(|team| &team.players).all(|player| seen.insert(player)) {
        return Err("players: the same account is there twice");
    }
    // a rank counts the teams that were still playing: those that did as well or better.
    // 1 2 3 and 2 2 3 (time over) are possible, 1 1 3 and 1 3 3 3 are not
    let as_good = |rank: i32| game.teams.iter().filter(|team| team.rank <= rank).count();
    if game.teams.iter().any(|team| as_good(team.rank) as i32 != team.rank) {
        return Err("rank: number of teams still playing just before this one lost, itself included");
    }
    Ok(())
}

/// POST /internal/games: saves the result of a finished game.
/// 201: saved. 200: it was already saved. 4xx: the result is wrong, sending it again is useless.
/// 5xx: our side failed, game-server can send it again with the same id
pub async fn create(
    State(pool): State<PgPool>,
    body: Result<Json<GameResult>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(game) = body?;
    check(&game).map_err(|message| error(StatusCode::BAD_REQUEST, message))?;

    // all or nothing: without commit(), the database forgets the game and its players
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO games (id, nb_teams, team_size, duration_seconds) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(game.id)
    .bind(game.teams.len() as i32)
    .bind(game.teams[0].players.len() as i32)
    .bind(game.duration_seconds)
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        // game-server did not receive our first answer
        return Ok(StatusCode::OK);
    }

    for (i, team) in game.teams.iter().enumerate() {
        for player in &team.players {
            sqlx::query("INSERT INTO game_players (game_id, user_id, team, rank) VALUES ($1, $2, $3, $4)")
                .bind(game.id)
                .bind(player)
                .bind(i as i32 + 1)
                .bind(team.rank)
                .execute(&mut *tx)
                .await
                .map_err(|e| match &e {
                    sqlx::Error::Database(db) if db.is_foreign_key_violation() => {
                        error(StatusCode::BAD_REQUEST, "players: unknown account")
                    }
                    _ => e.into(),
                })?;
        }
    }
    tx.commit().await?;
    tracing::info!(game_id = %game.id, "game saved");

    Ok(StatusCode::CREATED)
}
