use crate::{app_state::Job, config::Config, views::Views};
use anyhow::{Context as _, Result};
use mail_send::{Credentials, SmtpClientBuilder, mail_builder::MessageBuilder};
use std::time::Duration;

pub(crate) struct Mailer {
    builder: SmtpClientBuilder<String>,
}

impl Mailer {
    pub(crate) fn new(config: &Config) -> Result<Self> {
        let credentials =
            Credentials::from((config.gmail_email.clone(), config.gmail_password.clone()));

        let builder = SmtpClientBuilder::new(String::from("smtp.gmail.com"), 587)
            .map_err(anyhow::Error::msg)
            .context("failed to construct mailer")?
            .implicit_tls(false)
            .timeout(Duration::from_secs(60))
            .credentials(credentials);
        Ok(Self { builder })
    }

    async fn send_message(&self, message: MessageBuilder<'_>) -> Result<()> {
        let mut client = self
            .builder
            .connect()
            .await
            .context("failed to connect to SMTP server")?;
        client
            .send(message)
            .await
            .context("failed to send an email")?;
        if let Err(err) = client.quit().await {
            log::warn!("failed to close SMTP connection: {err:?}");
        }
        Ok(())
    }

    async fn send_html_email(&self, subject: &str, body: String) {
        let message = MessageBuilder::new()
            .from(("HN Jobs app", "ibylich@gmail.com"))
            .to(("Ilya Bylich", "ibylich@gmail.com"))
            .subject(subject)
            .text_body("Fallback body, if you see it then something went wrong.")
            .html_body(body);

        match self.send_message(message).await {
            Ok(()) => log::info!("Email has been successfully sent!"),
            Err(err) => log::error!("{err:?}"),
        }
    }

    pub(crate) async fn send(&self, jobs: Vec<Job>) -> Result<()> {
        let body = Views::jobs_email(jobs)?;
        self.send_html_email("New jobs from HN", body).await;
        Ok(())
    }
}
