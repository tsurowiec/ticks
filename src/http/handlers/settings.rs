use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::services::Vapid;

pub async fn show(vapid: Section<Vapid>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Settings",
        props! { vapidPublicKey => vapid.public_key()? },
    ))
}
