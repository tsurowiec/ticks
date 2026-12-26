use laravel::http::NoContent;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{PushSubscription, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Subscribe {
    #[validate(required, url("https"), max_length(2048))]
    endpoint: String,
    #[validate(required, max_length(255))]
    p256dh: String,
    #[validate(required, max_length(255))]
    auth: String,
    #[validate(required, max_length(255))]
    timezone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Unsubscribe {
    #[validate(required)]
    endpoint: String,
}

/// Browsers repeat this on every visit, which keeps their timezone and user up to date.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Subscribe>,
) -> laravel::Result<NoContent> {
    if laravel::now().in_tz(&form.timezone).is_err() {
        invalid!(timezone => "The timezone is unknown.");
    }

    let mut subscription = PushSubscription::first_or_create(
        PushSubscription::endpoint.eq(&form.endpoint),
        create!(PushSubscription {
            user_id: user.id,
            p256dh: &form.p256dh,
            auth: &form.auth,
            timezone: &form.timezone,
            reminded_at: laravel::now(),
            ..
        }),
    )
    .await?;

    update!(subscription {
        user_id: user.id,
        p256dh: form.p256dh,
        auth: form.auth,
        timezone: form.timezone,
    })
    .await?;

    Ok(NoContent)
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Unsubscribe>,
) -> laravel::Result<NoContent> {
    PushSubscription::query()
        .filter(PushSubscription::user_id.eq(user.id) & PushSubscription::endpoint.eq(&form.endpoint))
        .delete()
        .await?;

    Ok(NoContent)
}
