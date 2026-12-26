use laravel::notification;
use laravel::time::Timestamp;

use crate::models::{PushSubscription, Task};
use crate::notifications::{WebPush, WebPushMessage};

pub struct TaskReminder {
    pub task: Task,
    /// Days from the user's today until the due date.
    pub days_left: i32,
    pub expires_at: Timestamp,
}

#[notification]
impl TaskReminder {
    #[via(WebPush)]
    fn web_push(&self, _subscription: &PushSubscription) -> WebPushMessage {
        let body = match self.days_left {
            0 => "Today".to_owned(),
            1 => "Tomorrow".to_owned(),
            days => format!("In {days} days"),
        };

        WebPushMessage {
            title: self.task.title.clone(),
            body,
            tag: format!("task-{}", self.task.id),
            expires_at: self.expires_at,
        }
    }
}
