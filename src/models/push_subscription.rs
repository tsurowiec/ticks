use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::notification::Receives;
use laravel::time::Timestamp;

use crate::models::User;
use crate::notifications::{WebPush, WebPushRoute};

/// A browser that gets a user's reminders.
#[model]
pub struct PushSubscription {
    pub id: u64,
    pub user_id: u64,
    /// The URL at the browser's push service that delivers to this browser.
    pub endpoint: String,
    #[serde(skip)]
    pub p256dh: String,
    #[serde(skip)]
    pub auth: String,
    /// The browser's timezone, which decides when it is 08:00 and 20:00.
    pub timezone: String,
    /// Reminders due up to this moment have been handled.
    pub reminded_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Receives<WebPush> for PushSubscription {
    fn route(&self) -> Option<WebPushRoute> {
        Some(WebPushRoute {
            endpoint: self.endpoint.clone(),
            p256dh: self.p256dh.clone(),
            auth: self.auth.clone(),
        })
    }
}

#[factory(PushSubscription)]
pub struct PushSubscriptionFactory;

impl PushSubscriptionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PushSubscription> {
        create!(PushSubscription {
            user: User::factory(),
            endpoint: format!("https://push.example.com/{}", fake.unique().email()),
            p256dh: "BLMbF9ffKBiWQLCKvTHb6LO8Nb6dcUh6TItC455vu2kElga6PQvUmaFyCdykxY2nOSSL3yKgfbmFLRTUaGv4yV8",
            auth: "xS03Fi5ErfTNH_l9WHE9Ig",
            timezone: "Europe/Warsaw",
            reminded_at: laravel::now(),
        })
    }
}
