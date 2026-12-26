use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;
use laravel::notification;
use laravel::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime, civil::Date};

use crate::models::{PushSubscription, Task, TaskKind};
use crate::notifications::TaskReminder;

const MORNING: i8 = 8;
// TODO: Remove this extra reminder when testing is done...
const TESTING: i8 = 11;
const EVENING: i8 = 20;

/// Send the 08:00 and 20:00 reminders that are due in each subscribed browser's timezone.
#[command("reminders:send")]
async fn send_reminders(console: &mut Console) -> laravel::Result<()> {
    let mut sent = 0;

    for subscription in PushSubscription::all().await? {
        match remind(&subscription).await {
            Ok(count) => sent += count,
            Err(error) => laravel::report(error),
        }
    }

    console.success(format!("{sent} reminders queued."));

    Ok(())
}

async fn remind(subscription: &PushSubscription) -> laravel::Result<usize> {
    let now = laravel::now().in_tz(&subscription.timezone)?;

    let Some((hour, due_at)) = latest_reminder(&now, &subscription.timezone)? else {
        return Ok(0);
    };

    let today = now.date();
    let expires_at = now.tomorrow()?.start_of_day()?.timestamp();

    db::transaction(async |_| {
        // Claiming the reminder first keeps two runs from both sending it...
        let claimed = update!(
            PushSubscription::query().filter(
                PushSubscription::id.eq(subscription.id) & PushSubscription::reminded_at.lt(due_at)
            ) {
                reminded_at: laravel::now(),
            }
        )
        .await?;

        if claimed == 0 {
            return Ok(0);
        }

        let tasks = tasks_to_remind(subscription.user_id, hour, today).await?;
        let count = tasks.len();

        for (task, days_left) in tasks {
            notification::to(subscription)
                .queue(TaskReminder {
                    task,
                    days_left,
                    expires_at,
                })
                .await?;
        }

        Ok(count)
    })
    .await
}

/// The last reminder time that has passed today. Going back only to midnight means that a scheduler
/// that was down catches up, without calling yesterday's "tomorrow" by the wrong name.
fn latest_reminder(now: &ZonedDateTime, timezone: &str) -> laravel::Result<Option<(i8, Timestamp)>> {
    for hour in [EVENING, TESTING, MORNING] {
        let due_at = now.date().at(hour, 0, 0, 0).in_tz(timezone)?.timestamp();

        if due_at <= now.timestamp() {
            return Ok(Some((hour, due_at)));
        }
    }

    Ok(None)
}

async fn tasks_to_remind(user_id: u64, hour: i8, today: Date) -> laravel::Result<Vec<(Task, i32)>> {
    let days: &[i32] = match hour {
        EVENING => &[0, 1, 7],
        TESTING => &[1],
        _ => &[0],
    };
    let mut reminders = Vec::new();

    for &days_left in days {
        let mut query = Task::query().filter(
            Task::user_id.eq(user_id)
                & Task::is_muted.eq(false)
                & Task::due_date.eq(today.checked_add(days_left.days())?)
                & Task::completed_at.is_null(),
        );

        if days_left == 7 {
            query = query.filter(Task::kind.eq(TaskKind::Countdown));
        } else if hour == EVENING && days_left == 0 {
            query = query.filter(Task::kind.eq(TaskKind::Task));
        }

        let tasks = query.order_by(Task::id).get().await?;

        reminders.extend(tasks.into_iter().map(|task| (task, days_left)));
    }

    Ok(reminders)
}
