use laravel::ai::Schema;
use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::{Dates, Span, Timestamp, civil::Date, today};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    #[default]
    pub kind: TaskKind,
    pub title: String,
    pub due_date: Option<Date>,
    /// Where a repeating countdown started, such as the date of birth for a birthday.
    pub base_date: Option<Date>,
    pub link: Option<String>,
    pub description: Option<String>,
    pub repeat_every: Option<i32>,
    pub repeat_unit: Option<RepeatUnit>,
    pub repeat_from: Option<RepeatFrom>,
    /// How many times the task repeats in total, or `None` to repeat forever.
    pub count: Option<i32>,
    #[default]
    pub occurrence: i32,
    /// Whether the task is left out of reminders.
    #[default]
    pub is_muted: bool,
    pub completed_at: Option<Timestamp>,
    pub previous_task_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Task {
    /// The user's open tasks and countdowns, with the soonest due first.
    pub async fn open_for(user: &User) -> laravel::Result<Vec<Task>> {
        Task::query()
            .filter(Task::user_id.eq(user.id) & Task::completed_at.is_null())
            .order_by(Task::due_date)
            .order_by(Task::id)
            .get()
            .await
    }

    /// The tasks completed in the last 25 hours, which the pages narrow to today in the user's own timezone.
    pub async fn recently_completed_for(user: &User) -> laravel::Result<Vec<Task>> {
        Task::query()
            .filter(
                Task::user_id.eq(user.id)
                    & Task::kind.eq(TaskKind::Task)
                    & Task::completed_at.ge(laravel::now().minus(25.hours())),
            )
            .order_by(Task::completed_at.desc())
            .order_by(Task::id.desc())
            .get()
            .await
    }

    /// Complete the task and create its next occurrence, if any are left.
    pub async fn complete(&self) -> laravel::Result<Option<Task>> {
        db::transaction(async |_| {
            let completed = update!(
                Task::query().filter(Task::id.eq(self.id) & Task::completed_at.is_null()) {
                    completed_at: laravel::now(),
                }
            )
            .await?;

            if completed == 0 || self.count.is_some_and(|count| self.occurrence >= count) {
                return Ok(None);
            }

            let Some(due_date) = self.next_due_date()? else {
                return Ok(None);
            };

            let next = create!(Task {
                due_date: due_date,
                occurrence: self.occurrence + 1,
                completed_at: None::<Timestamp>,
                previous_task_id: self.id,
                ..self.replicate()
            })
            .await?;

            Ok(Some(next))
        })
        .await
    }

    /// Reopen the task and remove the occurrence that completing it created.
    ///
    /// Returns `false` without changing anything if that next occurrence is already completed.
    pub async fn reopen(&self) -> laravel::Result<bool> {
        db::transaction(async |_| {
            if let Some(next) = Task::first_where(Task::previous_task_id.eq(self.id)).await? {
                if next.completed_at.is_some() {
                    return Ok(false);
                }

                next.delete().await?;
            }

            update!(Task::query().filter(Task::id.eq(self.id)) {
                completed_at: None::<Timestamp>,
            })
            .await?;

            Ok(true)
        })
        .await
    }

    /// Close the countdowns whose date has passed, creating the next occurrence of those that repeat.
    pub async fn advance_countdowns() -> laravel::Result<usize> {
        let passed = Task::query()
            .filter(Task::kind.eq(TaskKind::Countdown) & Task::completed_at.is_null() & Task::due_date.lt(today()))
            .get()
            .await?;
        let closed = passed.len();

        for countdown in passed {
            let mut next = countdown.complete().await?;

            while let Some(missed) = next.filter(|next| next.due_date.is_some_and(|date| date < today())) {
                next = missed.complete().await?;
            }
        }

        Ok(closed)
    }

    fn next_due_date(&self) -> laravel::Result<Option<Date>> {
        let (Some(every), Some(unit)) = (self.repeat_every, self.repeat_unit) else {
            return Ok(None);
        };

        let from_due_date = self.kind == TaskKind::Countdown || self.repeat_from == Some(RepeatFrom::DueDate);
        let start = self.due_date.filter(|_| from_due_date).unwrap_or_else(today);

        let interval = match unit {
            RepeatUnit::Days => Span::new().try_days(every)?,
            RepeatUnit::Weeks => Span::new().try_weeks(every)?,
            RepeatUnit::Months => Span::new().try_months(every)?,
            RepeatUnit::Years => Span::new().try_years(every)?,
        };

        Ok(Some(start.checked_add(interval)?))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    #[default]
    Task,
    /// Counts the days until its due date and can't be completed.
    Countdown,
}

impl TaskKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Task => "Task",
            Self::Countdown => "Countdown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum RepeatUnit {
    Days,
    Weeks,
    Months,
    Years,
}

/// The date the next due date is calculated from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Schema)]
#[serde(rename_all = "snake_case")]
pub enum RepeatFrom {
    DueDate,
    CompletedDate,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn update(user: &User, task: &Task) -> Access {
        Self::owns(user, task)
    }

    pub fn complete(user: &User, task: &Task) -> Access {
        if task.kind == TaskKind::Countdown {
            return Access::deny_as_not_found();
        }

        Self::owns(user, task)
    }

    pub fn delete(user: &User, task: &Task) -> Access {
        Self::owns(user, task)
    }
}

impl TaskPolicy {
    fn owns(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            user: User::factory(),
            title: fake.sentence(),
        })
    }
}
