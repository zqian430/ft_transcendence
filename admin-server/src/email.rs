//! Sending emails over SMTP: to Mailpit by default, to a real server once SMTP_HOST is set
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};
use std::{env, error::Error, fs, sync::LazyLock, time::Duration};

type Transport = AsyncSmtpTransport<Tokio1Executor>;

/// a mail server that has not taken the email after this time counts as a failure
const TIMEOUT: Duration = Duration::from_secs(15);

/// how to reach the mail server, and the address the emails come from
pub struct Mailer {
    transport: Transport,
    from: Mailbox,
}

/// loaded at startup (see main.rs); this only reads the settings, it does not connect
pub static MAILER: LazyLock<Mailer> = LazyLock::new(|| {
    let host = env::var("SMTP_HOST").unwrap_or_default();
    if host.is_empty() {
        tracing::info!("SMTP_HOST is empty: emails go to Mailpit");
        return Mailer {
            // no encryption, no password: Mailpit is on the internal docker network
            transport: Transport::builder_dangerous(required_env("MAILPIT_HOST"))
                .port(1025)
                .build(),
            from: "noreply@localhost".parse().expect("valid address"),
        };
    }

    let port: u16 = required_env("SMTP_PORT")
        .parse()
        .expect("SMTP_PORT must be a port number");
    let password_file = required_env("SMTP_PASSWORD_FILE");
    let password = fs::read_to_string(&password_file)
        .unwrap_or_else(|e| panic!("cannot read {password_file}: {e}"));
    let password = password.trim();
    if password.is_empty() {
        panic!("{password_file} is empty: it is required when SMTP_HOST is set");
    }

    // both check the certificate and refuse to continue without encryption, so the
    // password never travels in clear. Port 465 is encrypted from the first byte,
    // the others (587) start in clear then must switch to TLS (STARTTLS)
    let builder = if port == 465 {
        Transport::relay(&host)
    } else {
        Transport::starttls_relay(&host)
    }
    .expect("cannot prepare TLS for SMTP_HOST");

    tracing::info!("emails go through {host}:{port}");
    Mailer {
        transport: builder
            .port(port)
            .credentials(Credentials::new(
                required_env("SMTP_USER"),
                password.to_string(),
            ))
            .build(),
        from: required_env("SMTP_FROM")
            .parse()
            .expect("SMTP_FROM must be an email address"),
    }
});

/// public address of the site, without a final "/": the start of every link in an email.
/// Never use the Host header instead: the sender of the request chooses it
pub static SITE_URL: LazyLock<String> = LazyLock::new(|| required_env("SITE_URL"));

/// reads an environment variable, stops the server if it is missing or empty
fn required_env(name: &str) -> String {
    env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| panic!("environment variable {name} is not set"))
}

/// sends an email in the background: the request does not wait for the mail server, so
/// its duration does not tell whether an email was sent. A failure is only logged
#[allow(dead_code)] // no caller yet: remove this line with the first one (#316)
pub fn send(to: String, subject: &'static str, body: String) {
    tokio::spawn(async move {
        // never log the body: it contains one-time links
        match deliver(&to, subject, body).await {
            Ok(()) => tracing::info!(subject, "email sent"),
            Err(e) => tracing::error!(error = %e, subject, "cannot send email"),
        }
    });
}

/// builds the email (plain text) and gives it to the mail server
async fn deliver(
    to: &str,
    subject: &str,
    body: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let email = Message::builder()
        .from(MAILER.from.clone())
        .to(Mailbox::new(None, to.parse::<Address>()?))
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body)?;
    // covers the whole exchange, lettre's own timeout only covers each step
    tokio::time::timeout(TIMEOUT, MAILER.transport.send(email)).await??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// needs a running Mailpit (docker compose does not publish its SMTP port):
    /// docker run --rm -p 127.0.0.1:1025:1025 -p 127.0.0.1:8025:8025 axllent/mailpit
    /// MAILPIT_HOST=localhost SITE_URL=https://localhost:8443 cargo test -- --ignored
    #[tokio::test]
    #[ignore = "needs Mailpit"]
    async fn delivers_an_email() {
        let body = format!("Hello é,\n\n{}/example?token=test\n", *SITE_URL);
        deliver("player@example.com", "Test email", body)
            .await
            .unwrap();
    }

    /// run it with Mailpit stopped, and "--nocapture" to read the log: the error is
    /// there without the body, and the program goes on
    #[tokio::test]
    #[ignore = "needs MAILPIT_HOST and SITE_URL"]
    async fn a_failed_send_is_only_logged() {
        tracing_subscriber::fmt::init();
        let body = format!("{}/example?token=test\n", *SITE_URL);
        send("player@example.com".to_string(), "Test email", body);
        tokio::time::sleep(Duration::from_secs(1)).await;
        tracing::info!("still running");
    }
}
