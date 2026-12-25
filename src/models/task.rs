use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::{Span, Timestamp, civil::Date, today};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub due_date: Option<Date>,
    pub link: Option<String>,
    pub description: Option<String>,
    pub repeat_every: Option<i32>,
    pub repeat_unit: Option<RepeatUnit>,
    pub repeat_from: Option<RepeatFrom>,
    /// How many times the task repeats in total, or `None` to repeat forever.
    pub count: Option<i32>,
    #[default]
    pub occurrence: i32,
    pub completed_at: Option<Timestamp>,
    pub previous_task_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Task {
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

    fn next_due_date(&self) -> laravel::Result<Option<Date>> {
        let (Some(every), Some(unit)) = (self.repeat_every, self.repeat_unit) else {
            return Ok(None);
        };

        let start = match self.repeat_from {
            Some(RepeatFrom::DueDate) => self.due_date.unwrap_or_else(today),
            _ => today(),
        };

        let interval = match unit {
            RepeatUnit::Days => Span::new().try_days(every)?,
            RepeatUnit::Weeks => Span::new().try_weeks(every)?,
            RepeatUnit::Months => Span::new().try_months(every)?,
            RepeatUnit::Years => Span::new().try_years(every)?,
        };

        Ok(Some(start.checked_add(interval)?))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RepeatUnit {
    Days,
    Weeks,
    Months,
    Years,
}

/// The date the next due date is calculated from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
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
