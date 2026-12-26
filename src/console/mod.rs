mod advance_countdowns;
mod create_user;
mod generate_vapid_key;
mod inspire;
mod send_reminders;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("countdowns:advance").hourly().without_overlapping();
    // Every timezone's 08:00 and 20:00 falls on a multiple of 15 minutes in UTC, so these runs hit them all...
    schedule
        .command("reminders:send")
        .every_five_minutes()
        .without_overlapping();
}
