//! PostgreSQL connection pool
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use std::{env, fs, time::Duration};

/// reads an environment variable, stops the server if it is missing
fn required_env(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("environment variable {name} is not set"))
}

/// connects to PostgreSQL with the settings given by docker compose
pub async fn connect() -> PgPool {
    let password_file = required_env("POSTGRES_PASSWORD_FILE");
    let password = fs::read_to_string(&password_file)
        .unwrap_or_else(|e| panic!("cannot read {password_file}: {e}"));
    let port: u16 = required_env("POSTGRES_PORT")
        .parse()
        .expect("POSTGRES_PORT must be a port number");

    let options = PgConnectOptions::new()
        .host(&required_env("POSTGRES_HOST"))
        .port(port)
        .database(&required_env("POSTGRES_DB"))
        .username(&required_env("POSTGRES_USER"))
        .password(password.trim());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await
        .expect("cannot connect to PostgreSQL");

    // applies the files of migrations/ that were not applied yet
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("database migrations failed");

    pool
}