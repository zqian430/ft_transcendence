//! achievements of a player, computed from the saved games
use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use sqlx::PgPool;

use crate::auth::session::CurrentUser;
use crate::error::ApiError;

/// unlocked when progress = goal
#[derive(Serialize)]
pub struct Achievement {
    name: &'static str,
    description: &'static str,
    progress: i64, // never above the goal: 10 / 10, not 37 / 10
    goal: i64,
}

/// GET /api/users/{id}/achievements: all the achievements, unlocked or not, always in the same order.
/// For logged-in users only, like the profile. An unknown user has no progress
pub async fn list(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    _: CurrentUser,
) -> Result<Json<Vec<Achievement>>, ApiError> {
    let (games, wins, team_wins) = sqlx::query_as::<_, (i64, i64, i64)>(
        "SELECT count(*), \
                count(*) FILTER (WHERE rank = 1), \
                count(*) FILTER (WHERE rank = 1 AND team_size > 1) \
         FROM game_players JOIN games ON games.id = game_players.game_id \
         WHERE user_id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;

    // to add an achievement, add a line here
    let achievements = [
        ("First game", "Play a game", games, 1),
        ("Regular", "Play 10 games", games, 10),
        ("Veteran", "Play 50 games", games, 50),
        ("First win", "Win a game", wins, 1),
        ("Champion", "Win 10 games", wins, 10),
        ("Team player", "Win a game with a teammate", team_wins, 1),
    ];
    let achievements = achievements.map(|(name, description, count, goal)| Achievement {
        name,
        description,
        progress: count.min(goal),
        goal,
    });
    Ok(Json(achievements.into()))
}
