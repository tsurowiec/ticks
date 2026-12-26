mod advance_countdowns;
mod create_user;
mod generate_vapid_key;
mod send_reminders;

use laravel::schedule::{self, Schedule};

/// 08:00 and 20:00 in Poland, at both its summer and winter time, because schedules run in UTC.
/// Everything shares these hours so that the server can sleep in between.
const REMINDER_HOURS: &str = "0 6,7,18,19 * * *";

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Blocking, so that the reminders include the countdowns it creates...
    schedule
        .command("countdowns:advance")
        .cron(REMINDER_HOURS)
        .without_overlapping()
        .blocking();
    schedule
        .command("reminders:send")
        .cron(REMINDER_HOURS)
        .without_overlapping();
}
