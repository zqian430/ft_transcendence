//! Sending emails over SMTP: to Mailpit by default, to a real server once SMTP_HOST is set
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};
use std::{error::Error, sync::LazyLock, time::Duration};

use crate::config::CONFIG;

type Transport = AsyncSmtpTransport<Tokio1Executor>;

/// a mail server that has not taken the email after this time counts as a failure
const TIMEOUT: Duration = Duration::from_secs(15);

/// loaded at startup (see main.rs); this only prepares the connection, it does not connect
pub static TRANSPORT: LazyLock<Transport> = LazyLock::new(|| {
    let mail = &CONFIG.mail;
    let Some((user, password)) = &mail.login else {
        // no encryption, no password: Mailpit is on the internal docker network
        return Transport::builder_dangerous(&mail.host).port(mail.port).build();
    };

    // both check the certificate and refuse to continue without encryption, so the
    // password never travels in clear. Port 465 is encrypted from the first byte,
    // the others (587) start in clear then must switch to TLS (STARTTLS)
    let builder = if mail.port == 465 {
        Transport::relay(&mail.host)
    } else {
        Transport::starttls_relay(&mail.host)
    }
    .expect("cannot prepare TLS for SMTP_HOST");

    builder
        .port(mail.port)
        .credentials(Credentials::new(user.clone(), password.clone()))
        .build()
});

/// sends an email in the background: the request does not wait for the mail server, so
/// its duration does not tell whether an email was sent. A failure is only logged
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
        .from(CONFIG.mail.from.clone())
        .to(Mailbox::new(None, to.parse::<Address>()?))
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body)?;
    // covers the whole exchange, lettre's own timeout only covers each step
    tokio::time::timeout(TIMEOUT, TRANSPORT.send(email)).await??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// needs a running Mailpit (docker compose does not publish its SMTP port):
    /// docker run --rm -p 127.0.0.1:1025:1025 -p 127.0.0.1:8025:8025 axllent/mailpit
    /// cargo test delivers -- --ignored
    #[tokio::test]
    #[ignore = "needs Mailpit"]
    async fn delivers_an_email() {
        let body = format!("Hello é,\n\n{}/example?token=test\n", CONFIG.site_url);
        deliver("player@example.com", "Test email", body)
            .await
            .unwrap();
    }

    /// run it with Mailpit stopped, and "--nocapture" to read the log: the error is
    /// there without the body, and the program goes on
    #[tokio::test]
    async fn a_failed_send_is_only_logged() {
        tracing_subscriber::fmt::init();
        let body = format!("{}/example?token=test\n", CONFIG.site_url);
        send("player@example.com".to_string(), "Test email", body);
        tokio::time::sleep(Duration::from_secs(1)).await;
        tracing::info!("still running");
    }
}
