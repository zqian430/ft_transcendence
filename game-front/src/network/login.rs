//! the login of the platform: its popup, and the token that opens the connection

use std::sync::mpsc::Sender;

use bevy::prelude::*;
use serde::Deserialize;
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlElement, Response};

use super::NetEvent;

// false in "make bin": there is no web page around the game
const IN_BROWSER: bool = cfg!(target_arch = "wasm32");

#[wasm_bindgen]
extern "C" {
    // the login popup of the platform (web-front/src/auth/LoginPopup.tsx)
    #[wasm_bindgen(js_namespace = window, js_name = openLogin, catch)]
    fn js_open_login() -> Result<(), JsValue>;
}

pub fn open_login() {
    if js_open_login().is_err() {
        warn!("the login popup is not on this page");
    }
}

/// the popup had the keyboard: gives it back to the game, false if the popup is still there
pub fn focus_game() -> bool {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return false;
    };
    let Ok(Some(canvas)) = document.query_selector("canvas") else {
        return false;
    };
    if let Some(canvas) = canvas.dyn_ref::<HtmlElement>() {
        let _ = canvas.focus();
    }
    document.active_element() == Some(canvas)
}

/// the page sends "loggedin" when the player has logged in
pub fn listen_login(sender: Sender<NetEvent>) {
    if !IN_BROWSER {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let on_login = Closure::<dyn FnMut()>::new(move || {
        let _ = sender.send(NetEvent::LoggedIn);
    });
    // forget: the callback must live as long as the page
    let _ = window.add_event_listener_with_callback("loggedin", on_login.as_ref().unchecked_ref());
    on_login.forget();
}

#[derive(Deserialize)]
struct TokenAnswer {
    token: String,
}

/// asks for a token without blocking the game: the answer comes later as a NetEvent
pub fn request_token(sender: Sender<NetEvent>) {
    if !IN_BROWSER {
        let _ = sender.send(NetEvent::Failed);
        return;
    }
    spawn_local(async move {
        let event = match fetch_token().await {
            Ok(Some(token)) => NetEvent::Token(token),
            Ok(None) => NetEvent::LoggedOut,
            Err(e) => {
                warn!("no game token: {e:?}");
                NetEvent::Failed
            }
        };
        let _ = sender.send(event);
    });
}

// None: nobody is logged in
async fn fetch_token() -> Result<Option<String>, JsValue> {
    // asked first: a token refused with a 401 would show an error in the browser console
    let me = get("/api/auth/me").await?;
    if me.trim() == "null" {
        return Ok(None);
    }
    let answer = get("/api/auth/game-token").await?;
    serde_json::from_str::<TokenAnswer>(&answer)
        .map(|answer| Some(answer.token))
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

async fn get(url: &str) -> Result<String, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let response = JsFuture::from(window.fetch_with_str(url))
        .await?
        .dyn_into::<Response>()?;
    if !response.ok() {
        let message = format!("{url}: status {}", response.status());
        return Err(JsValue::from_str(&message));
    }
    let text = JsFuture::from(response.text()?).await?;
    text.as_string().ok_or_else(|| JsValue::from_str("no text"))
}
