//! public API: the decks of the user who owns the API key
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::api_key;
use crate::auth::{ApiError, bad_body, error};

/// cards a deck can contain: same names as game-server/engine/cards.json
const CARDS: [&str; 11] = [
    "Archer", "Bombo", "Cochonlier", "Tower", "Wall", "Fireball",
    "Shield", "War drum", "Freeze", "Heal", "Vision",
];

/// number of cards in a deck (same number in the CHECK of the decks table)
const DECK_SIZE: usize = 8;

/// a deck, as stored in the database and as sent to the client
#[derive(Serialize, sqlx::FromRow)]
pub struct Deck {
    id: i64,
    pub name: String,
    pub cards: Vec<String>,
}

/// body of POST /api/decks and PUT /api/decks/{id}
#[derive(Deserialize)]
pub struct DeckRequest {
    pub name: String,
    pub cards: Vec<String>,
}

/// the details are for the logs only
pub fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "deck query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// the database refused to write a deck
fn write_error(e: sqlx::Error) -> ApiError {
    match &e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            error(StatusCode::CONFLICT, "you already have a deck with this name")
        }
        _ => internal_error(e),
    }
}

/// this deck does not exist, or belongs to someone else: same answer for both
pub fn not_found() -> ApiError {
    error(StatusCode::NOT_FOUND, "deck not found")
}

/// checks the rules of a deck before writing it; the error is the message to show
pub fn check(deck: &DeckRequest) -> Result<(), String> {
    let bad = |message: &str| Err(message.to_string());

    let name = deck.name.trim();
    if !(1..=30).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return bad("name: 1-30 characters");
    }
    if deck.cards.len() != DECK_SIZE {
        return bad("cards: a deck has exactly 8 cards");
    }
    for (i, card) in deck.cards.iter().enumerate() {
        if !CARDS.contains(&card.as_str()) {
            return bad(&format!("cards: unknown card {card}"));
        }
        // already seen among the cards before this one
        if deck.cards[..i].contains(card) {
            return bad(&format!("cards: {card} is there twice"));
        }
    }
    Ok(())
}

/// every deck of this user (also used by the export)
pub async fn find_all(pool: &PgPool, user_id: i64) -> Result<Vec<Deck>, ApiError> {
    sqlx::query_as::<_, Deck>("SELECT id, name, cards FROM decks WHERE user_id = $1 ORDER BY id")
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(internal_error)
}

/// GET /api/decks: every deck of the user
pub async fn list(
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<Json<Vec<Deck>>, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    Ok(Json(find_all(&pool, user_id).await?))
}

/// GET /api/decks/{id}: one deck
pub async fn read(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Json<Deck>, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;

    let deck = sqlx::query_as::<_, Deck>(
        "SELECT id, name, cards FROM decks WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    deck.map(Json).ok_or_else(not_found)
}

/// POST /api/decks: creates a deck
pub async fn create(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    body: Result<Json<DeckRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<Deck>), ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    let Json(req) = body.map_err(bad_body)?;
    check(&req).map_err(|message| error(StatusCode::BAD_REQUEST, &message))?;

    let deck = sqlx::query_as::<_, Deck>(
        "INSERT INTO decks (user_id, name, cards) VALUES ($1, $2, $3) RETURNING id, name, cards",
    )
    .bind(user_id)
    .bind(req.name.trim())
    .bind(&req.cards)
    .fetch_one(&pool)
    .await
    .map_err(write_error)?;

    Ok((StatusCode::CREATED, Json(deck)))
}

/// PUT /api/decks/{id}: replaces the name and the cards of a deck
pub async fn update(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    body: Result<Json<DeckRequest>, JsonRejection>,
) -> Result<Json<Deck>, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    let Json(req) = body.map_err(bad_body)?;
    check(&req).map_err(|message| error(StatusCode::BAD_REQUEST, &message))?;

    let deck = sqlx::query_as::<_, Deck>(
        "UPDATE decks SET name = $1, cards = $2 WHERE id = $3 AND user_id = $4 \
         RETURNING id, name, cards",
    )
    .bind(req.name.trim())
    .bind(&req.cards)
    .bind(id)
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(write_error)?;

    deck.map(Json).ok_or_else(not_found)
}

/// DELETE /api/decks/{id}: deletes a deck
pub async fn remove(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;

    let result = sqlx::query("DELETE FROM decks WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(&pool)
        .await
        .map_err(internal_error)?;

    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}