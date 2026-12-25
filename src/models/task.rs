use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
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
    #[default]
    pub count: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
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
