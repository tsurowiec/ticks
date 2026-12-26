use laravel::notification;
use laravel::time::Timestamp;

use crate::models::PushSubscription;
use crate::notifications::{WebPush, WebPushMessage};

pub struct TestReminder {
    pub expires_at: Timestamp,
}

#[notification]
impl TestReminder {
    #[via(WebPush)]
    fn web_push(&self, _subscription: &PushSubscription) -> WebPushMessage {
        WebPushMessage {
            title: "🔔 Test notification".to_owned(),
            body: "Reminders work on this device.".to_owned(),
            tag: "test".to_owned(),
            expires_at: self.expires_at,
        }
    }
}
