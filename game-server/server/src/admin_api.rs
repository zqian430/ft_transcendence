//! calls to the internal routes of admin-server

use std::{env, fs, sync::LazyLock, time::Duration};

use reqwest::{Client, Method, RequestBuilder};
use tracing::{info, warn};

use crate::constants::{ADMIN_SERVER_URL_ENV, INTERNAL_API_SECRET_FILE_ENV};

static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

/// address of admin-server and secret shared with it
static CONFIG: LazyLock<(String, String)> = LazyLock::new(|| {
    let read = |name: &str| {
        env::var(name).unwrap_or_else(|_| panic!("environment variable {name} is not set"))
    };
    let url = read(ADMIN_SERVER_URL_ENV);
    let path = read(INTERNAL_API_SECRET_FILE_ENV);
    let secret = fs::read_to_string(path).expect("cannot read the internal api secret");
    (url, secret.trim().to_string())
});

/// a request to an internal route of admin-server, ready to be sent
pub fn request(method: Method, route: &str) -> RequestBuilder {
    let (url, secret) = &*CONFIG;
    HTTP_CLIENT
        .request(method, format!("{url}/internal/{route}"))
        .bearer_auth(secret)
        .timeout(Duration::from_secs(5))
}

/// checks at startup that admin-server answers and accepts the secret
pub async fn check() {
    let ping = request(Method::GET, "ping").send().await;
    match ping.and_then(|response| response.error_for_status()) {
        Ok(_) => info!("admin-server answers"),
        Err(err) => warn!("cannot call admin-server: {err}"),
    }
}
