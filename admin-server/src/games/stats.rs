//! statistics of the players and leaderboard, read from the view player_stats (migration 0013)
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;
use sqlx::PgPool;

use crate::auth::session::CurrentUser;
use crate::error::{ApiError, error};

#[derive(Serialize, sqlx::FromRow)]
pub struct Stats {
    games: i64,
    wins: i64,
    losses: i64,
    xp: i64,
    level: i64,
}

/// GET /api/users/{id}/stats: the statistics of any user, for logged-in users only, like the profile
pub async fn read(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    _: CurrentUser,
) -> Result<Json<Stats>, ApiError> {
    let stats = sqlx::query_as::<_, Stats>(
        "SELECT games, wins, losses, xp, level FROM player_stats WHERE user_id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?;

    stats.map(Json).ok_or_else(|| error(StatusCode::NOT_FOUND, "user not found"))
}

/// one line of the leaderboard
#[derive(Serialize, sqlx::FromRow)]
pub struct Place {
    position: i64,
    user_id: i64,
    username: String,
    games: i64,
    wins: i64,
    xp: i64,
    level: i64,
}

/// GET /api/leaderboard: the 50 players with the most XP, then the logged-in user if they are further down.
/// A user who never played is not in it
pub async fn leaderboard(
    State(pool): State<PgPool>,
    user: CurrentUser,
) -> Result<Json<Vec<Place>>, ApiError> {
    // rank() gives the same position to equal players (1, 2, 2, 4);
    // row_number() never does, so exactly 50 lines are kept
    let places = sqlx::query_as::<_, Place>(
        "SELECT position, user_id, username, games, wins, xp, level FROM ( \
             SELECT *, rank() OVER (ORDER BY xp DESC) AS position, \
                    row_number() OVER (ORDER BY xp DESC, user_id) AS line \
             FROM player_stats WHERE games > 0 \
         ) AS sorted \
         WHERE line <= 50 OR user_id = $1 ORDER BY line",
    )
    .bind(user.id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(places))
}
