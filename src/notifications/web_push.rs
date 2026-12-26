use laravel::http::client;
use laravel::notification;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use web_push::{ContentEncoding, SubscriptionInfo, VapidSignatureBuilder, WebPushMessageBuilder};

use crate::config::services::Vapid;
use crate::models::PushSubscription;

/// Shows a notification in a subscribed browser, through that browser's push service.
#[derive(Clone, Copy)]
pub struct WebPush;

#[derive(Debug, Serialize, Deserialize)]
pub struct WebPushRoute {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

/// The message `public/sw.js` receives.
#[derive(Debug, Serialize, Deserialize)]
pub struct WebPushMessage {
    pub title: String,
    pub body: String,
    /// A new notification replaces an earlier one with the same tag.
    pub tag: String,
    /// When the message stops being true, so it is no longer worth delivering.
    pub expires_at: Timestamp,
}

#[notification::channel(name = "web-push")]
impl WebPush {
    async fn send(route: WebPushRoute, message: WebPushMessage) -> laravel::Result<()> {
        let seconds_left = message.expires_at.as_second() - laravel::now().timestamp().as_second();

        let Some(ttl) = u32::try_from(seconds_left).ok().filter(|ttl| *ttl > 0) else {
            return Ok(());
        };

        let config = laravel::config();
        let vapid = config.section::<Vapid>();
        let Some(private_key) = vapid.private_key() else {
            return Err(laravel::abort_with(500, "VAPID_PRIVATE_KEY is not set"));
        };

        let subscription = SubscriptionInfo::new(route.endpoint.as_str(), &route.p256dh, &route.auth);
        let mut signature = VapidSignatureBuilder::from_base64(private_key, &subscription)?;
        signature.add_claim("sub", vapid.subject().unwrap_or(&config.app.url));

        let payload = serde_json::to_vec(&message)?;
        let mut push = WebPushMessageBuilder::new(&subscription);
        push.set_ttl(ttl);
        push.set_payload(ContentEncoding::Aes128Gcm, &payload);
        push.set_vapid_signature(signature.build()?);

        let Some(encrypted) = push.build()?.payload else {
            return Err(laravel::abort_with(500, "the push message has no payload"));
        };

        let response = client::post(&route.endpoint)
            .redact_url()
            .header("ttl", ttl.to_string())
            .header("content-encoding", encrypted.content_encoding.to_str())
            .headers(encrypted.crypto_headers)
            .body(encrypted.content, "application/octet-stream")
            .await?;

        // The browser unsubscribed, so this endpoint never works again...
        if response.status() == 404 || response.status() == 410 {
            PushSubscription::query()
                .filter(PushSubscription::endpoint.eq(&route.endpoint))
                .delete()
                .await?;

            return Ok(());
        }

        response.ensure_successful()?;

        Ok(())
    }
}
