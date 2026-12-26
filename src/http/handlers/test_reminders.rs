use laravel::http::NoContent;
use laravel::notification;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::models::{PushSubscription, User};
use crate::notifications::TestReminder;

#[laravel::input]
#[validate(authenticated)]
pub struct SendTestReminder {
    #[validate(required)]
    endpoint: String,
}

/// The delay leaves time to close the app or lock the phone first.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SendTestReminder>,
) -> laravel::Result<NoContent> {
    let subscription = PushSubscription::query()
        .filter(PushSubscription::user_id.eq(user.id) & PushSubscription::endpoint.eq(&form.endpoint))
        .first_or_fail()
        .await?;

    notification::to(&subscription)
        .queue(TestReminder {
            expires_at: (laravel::now() + 1.hours()).timestamp(),
        })
        .delay(2.minutes())
        .await?;

    Ok(NoContent)
}
