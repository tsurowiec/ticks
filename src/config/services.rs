use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use laravel::config::Section;
use p256::SecretKey;
use p256::elliptic_curve::Generate;
use web_push::VapidSignatureBuilder;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The key that identifies this server to browsers' push services. The public key is derived from it.
#[derive(Clone, Section)]
pub struct Vapid {
    #[env("VAPID_PRIVATE_KEY")]
    private_key: Option<String>,
    /// A `mailto:` or `https:` contact for the push services. Apple rejects messages without a valid one.
    #[env("VAPID_SUBJECT")]
    subject: Option<String>,
}

impl Vapid {
    pub fn private_key(&self) -> Option<&str> {
        self.private_key.as_deref().filter(|key| !key.is_empty())
    }

    pub fn subject(&self) -> Option<&str> {
        self.subject.as_deref().filter(|subject| !subject.is_empty())
    }

    /// The key browsers need to subscribe, or `None` when push notifications aren't set up.
    pub fn public_key(&self) -> laravel::Result<Option<String>> {
        let Some(private_key) = self.private_key() else {
            return Ok(None);
        };

        let public_key = VapidSignatureBuilder::from_base64_no_sub(private_key)?.get_public_key();

        Ok(Some(URL_SAFE_NO_PAD.encode(public_key)))
    }

    pub fn generate_private_key() -> String {
        URL_SAFE_NO_PAD.encode(SecretKey::generate().to_bytes())
    }
}
