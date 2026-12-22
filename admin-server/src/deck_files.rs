//! public API: export and import decks as JSON or CSV files, and delete several decks at once
use axum::{
    Json,
    body::Bytes,
    extract::{Query, State, rejection::{JsonRejection, QueryRejection}},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::collections::HashSet;

use crate::api_key;
use crate::auth::{ApiError, bad_body, error};
use crate::decks::{self, DeckRequest, internal_error};

/// first line of a CSV file
const CSV_HEADER: [&str; 9] = [
    "name", "card1", "card2", "card3", "card4", "card5", "card6", "card7", "card8",
];

/// ?format=json or ?format=csv
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Json,
    Csv,
}

#[derive(Deserialize)]
pub struct FormatQuery {
    format: Format,
}

/// body of POST /api/decks/bulk-delete
#[derive(Deserialize)]
pub struct BulkDeleteRequest {
    ids: Vec<i64>,
}

fn bad_request(message: &str) -> ApiError {
    error(StatusCode::BAD_REQUEST, message)
}

fn bad_format(_: QueryRejection) -> ApiError {
    bad_request("format: json or csv")
}

/// one line per deck: its name, then its 8 cards
fn to_csv(decks: &[decks::Deck]) -> Result<Vec<u8>, csv::Error> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record(CSV_HEADER)?;
    for deck in decks {
        writer.write_field(&deck.name)?;
        writer.write_record(&deck.cards)?;
    }
    writer.flush()?;
    Ok(writer.into_inner().expect("writing to memory cannot fail"))
}

fn from_csv(file: &[u8]) -> Result<Vec<DeckRequest>, csv::Error> {
    let mut reader = csv::Reader::from_reader(file);
    let mut decks = Vec::new();
    for line in reader.records() {
        let line = line?;
        let mut fields = line.iter().map(str::to_string);
        decks.push(DeckRequest {
            name: fields.next().unwrap_or_default(),
            cards: fields.collect(),
        });
    }
    Ok(decks)
}

/// reads the file and checks every deck, before anything is written
fn read_file(format: Format, file: &[u8]) -> Result<Vec<DeckRequest>, String> {
    let decks: Vec<DeckRequest> = match format {
        Format::Json => serde_json::from_slice(file).map_err(|e| format!("invalid JSON file: {e}"))?,
        Format::Csv => {
            // without this check, a file with no header would lose its first deck
            let header = CSV_HEADER.join(",");
            let text = file.strip_prefix(b"\xef\xbb\xbf").unwrap_or(file);
            if !text.starts_with(header.as_bytes()) {
                return Err(format!("the first line of the CSV file must be: {header}"));
            }
            from_csv(text).map_err(|e| format!("invalid CSV file: {e}"))?
        }
    };

    if decks.is_empty() {
        return Err("the file contains no deck".to_string());
    }
    let mut names = HashSet::new();
    for (i, deck) in decks.iter().enumerate() {
        decks::check(deck).map_err(|message| format!("deck {}: {message}", i + 1))?;
        // insert() returns false if the name was already in the set
        if !names.insert(deck.name.trim().to_lowercase()) {
            return Err(format!("deck {}: this name is twice in the file", i + 1));
        }
    }
    Ok(decks)
}

/// GET /api/decks/export?format=json|csv: downloads every deck of the user
pub async fn export(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    query: Result<Query<FormatQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    let Query(FormatQuery { format }) = query.map_err(bad_format)?;
    let decks = decks::find_all(&pool, user_id).await?;

    let failed = |e: String| {
        tracing::error!(error = %e, "deck export failed");
        error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
    };
    let (content_type, disposition, file) = match format {
        Format::Json => (
            "application/json",
            "attachment; filename=\"decks.json\"",
            serde_json::to_vec_pretty(&decks).map_err(|e| failed(e.to_string()))?,
        ),
        Format::Csv => (
            "text/csv; charset=utf-8",
            "attachment; filename=\"decks.csv\"",
            to_csv(&decks).map_err(|e| failed(e.to_string()))?,
        ),
    };

    Ok(([(header::CONTENT_TYPE, content_type), (header::CONTENT_DISPOSITION, disposition)], file))
}

/// POST /api/decks/import?format=json|csv: adds every deck of the file, or none if one is wrong.
/// A deck with the same name as a saved one replaces its cards
pub async fn import(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    query: Result<Query<FormatQuery>, QueryRejection>,
    file: Bytes,
) -> Result<Json<Value>, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    let Query(FormatQuery { format }) = query.map_err(bad_format)?;
    let decks = read_file(format, &file).map_err(|message| bad_request(&message))?;

    // all or nothing: without commit(), the database forgets every deck of the file
    let mut tx = pool.begin().await.map_err(internal_error)?;
    for deck in &decks {
        sqlx::query(
            "INSERT INTO decks (user_id, name, cards) VALUES ($1, $2, $3) \
             ON CONFLICT (user_id, lower(name)) DO UPDATE SET cards = EXCLUDED.cards",
        )
        .bind(user_id)
        .bind(deck.name.trim())
        .bind(&deck.cards)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;
    }
    tx.commit().await.map_err(internal_error)?;

    Ok(Json(json!({ "imported": decks.len() })))
}

/// POST /api/decks/bulk-delete: deletes every deck of the list, or none if one is not found
pub async fn bulk_delete(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    body: Result<Json<BulkDeleteRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let user_id = api_key::require_user(&pool, &headers).await?;
    let Json(req) = body.map_err(bad_body)?;
    // a set: the same id twice counts once
    let ids: HashSet<i64> = req.ids.into_iter().collect();

    let mut tx = pool.begin().await.map_err(internal_error)?;
    let result = sqlx::query("DELETE FROM decks WHERE user_id = $1 AND id = ANY($2)")
        .bind(user_id)
        .bind(ids.iter().copied().collect::<Vec<i64>>())
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

    // returning without commit() cancels the delete
    if result.rows_affected() != ids.len() as u64 {
        return Err(decks::not_found());
    }
    tx.commit().await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}