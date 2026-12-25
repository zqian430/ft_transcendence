//! profile pictures, stored in the avatars table
use axum::{
    body::Bytes,
    extract::{Path, State, rejection::BytesRejection},
    http::{
        HeaderMap, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, X_CONTENT_TYPE_OPTIONS},
    },
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::io::Cursor;

use crate::auth::{ApiError, error};
use crate::session;

/// biggest file we accept, 1 MB: same limit as nginx
const MAX_SIZE: usize = 1024 * 1024;

/// biggest picture we accept, in pixels: a small file can hide a huge picture,
/// which would fill the memory once decompressed
const MAX_SIDE: u32 = 1024;

/// width and height of the pictures we store
const SIDE: u32 = 256;

/// shown for a user who has no avatar; the file is copied into the program at compile time
const DEFAULT_AVATAR: &[u8] = include_bytes!("default_avatar.png");

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "avatar query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// reads the pixels of the picture and writes them into a new 256x256 PNG.
/// Nothing else of the received file is kept: no hidden code, no GPS position.
/// The error is the message to show
fn reencode(file: &[u8]) -> Result<Vec<u8>, &'static str> {
    let not_an_image = "avatar: not a valid PNG or JPEG";

    // the format comes from the first bytes of the file, never from its name
    let mut decoder = ImageReader::new(Cursor::new(file))
        .with_guessed_format()
        .map_err(|_| not_an_image)?
        .into_decoder()
        .map_err(|_| not_an_image)?;

    // only the header has been read so far: refuse a huge picture before decompressing it
    let (width, height) = decoder.dimensions();
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err("avatar: 1024 x 1024 pixels maximum");
    }

    // phones often save a photo lying on its side, with a note "turn it by 90 degrees"
    let orientation = decoder.orientation().map_err(|_| not_an_image)?;

    let picture = DynamicImage::from_decoder(decoder).map_err(|_| not_an_image)?;
    // fills the square: what is outside is cut, the picture is never stretched
    let mut avatar = picture.resize_to_fill(SIDE, SIDE, FilterType::Triangle);
    avatar.apply_orientation(orientation);

    let mut png = Cursor::new(Vec::new());
    // rgba8: red, green, blue and transparency, one byte each
    DynamicImage::from(avatar.to_rgba8())
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|_| not_an_image)?;
    Ok(png.into_inner())
}

/// PUT /api/users/me/avatar: the body is the PNG or JPEG file itself.
/// It replaces the old avatar
pub async fn update_me(
    State(pool): State<PgPool>,
    jar: CookieJar,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ApiError> {
    let Some((user_id, _)) = session::current_user(&pool, &jar).await.map_err(internal_error)? else {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    };
    let too_big = || error(StatusCode::PAYLOAD_TOO_LARGE, "avatar: 1 MB maximum");

    // axum stops reading a body at 2 MB, so a huge file never fills the memory
    let file = body.map_err(|rejection| match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => too_big(),
        status => error(status, "invalid request body"),
    })?;
    if file.len() > MAX_SIZE {
        return Err(too_big());
    }

    // pure calculation, a few milliseconds: run it outside the async threads
    let image = tokio::task::spawn_blocking(move || reencode(&file))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?
        .map_err(|message| error(StatusCode::BAD_REQUEST, message))?;

    sqlx::query(
        "INSERT INTO avatars (user_id, image) VALUES ($1, $2) \
         ON CONFLICT (user_id) DO UPDATE SET image = EXCLUDED.image",
    )
    .bind(user_id)
    .bind(image)
    .execute(&pool)
    .await
    .map_err(internal_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/users/{id}/avatar: the avatar of any user, or the default picture.
/// For logged-in users only, like the profile
pub async fn read(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if session::current_user(&pool, &jar).await.map_err(internal_error)?.is_none() {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    }

    // LEFT JOIN keeps a user without avatar: no row = unknown user, NULL image = no avatar
    let row = sqlx::query_scalar::<_, Option<Vec<u8>>>(
        "SELECT avatars.image FROM users \
         LEFT JOIN avatars ON avatars.user_id = users.id WHERE users.id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    let Some(image) = row else {
        return Err(error(StatusCode::NOT_FOUND, "user not found"));
    };
    let image = image.unwrap_or_else(|| DEFAULT_AVATAR.to_vec());

    // a fingerprint of the picture: another picture has another one
    let etag = format!("\"{}\"", hex::encode(Sha256::digest(&image)));
    let cache = [
        // the browser keeps the picture, but asks if it changed before showing it again
        (CACHE_CONTROL, "private, no-cache".to_string()),
        (ETAG, etag.clone()),
    ];

    // the browser already has this picture: no need to send it again
    if headers.get(IF_NONE_MATCH).is_some_and(|value| value.as_bytes() == etag.as_bytes()) {
        return Ok((StatusCode::NOT_MODIFIED, cache).into_response());
    }

    // nosniff: the browser must treat the file as a picture, never guess another type
    let kind = [(CONTENT_TYPE, "image/png"), (X_CONTENT_TYPE_OPTIONS, "nosniff")];
    Ok((cache, kind, image).into_response())
}
