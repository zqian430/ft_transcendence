//! the WebSocket of the browser

use std::sync::mpsc::Sender;

use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{CloseEvent, MessageEvent, WebSocket};

use super::NetEvent;

/// opens the connection: what happens on it comes later as NetEvents
pub fn open_socket(token: &str, sender: Sender<NetEvent>) -> Result<WebSocket, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let location = window.location();
    let scheme = if location.protocol()? == "https:" { "wss" } else { "ws" };
    // same address as the page
    let url = format!("{scheme}://{}/ws/game?token={token}", location.host()?);
    let socket = WebSocket::new(&url)?;

    {
        let sender = sender.clone();
        let on_open = Closure::<dyn FnMut()>::new(move || {
            let _ = sender.send(NetEvent::Opened);
        });
        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        on_open.forget();
    }
    {
        let sender = sender.clone();
        let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            if let Some(text) = event.data().as_string() {
                let _ = sender.send(NetEvent::Text(text));
            }
        });
        socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();
    }
    // also called when the connection could not open
    {
        let on_close = Closure::<dyn FnMut(CloseEvent)>::new(move |event: CloseEvent| {
            let _ = sender.send(NetEvent::Closed(event.code()));
        });
        socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();
    }
    Ok(socket)
}
