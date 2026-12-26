use laravel::console::{Console, command};

use crate::config::services::Vapid;

/// Generate a key for push notifications, to put in `.env`.
#[command("vapid:key")]
async fn generate_vapid_key(console: &mut Console) -> laravel::Result<()> {
    console.line(format!("VAPID_PRIVATE_KEY={}", Vapid::generate_private_key()));

    Ok(())
}
