use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::prelude::*;

use crate::http::handlers::{
    completed_tasks, home, passwords, push_subscriptions, search, sessions, settings, task_drafts, tasks,
    test_reminders,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route
            .get("/search", search::show)
            .with_head(Head::new().title("Search"));
        route
            .get("/task-drafts/create", task_drafts::create)
            .with_head(Head::new().title("Magic add"));
        route.post("/task-drafts", task_drafts::store);
        route
            .get("/tasks/create", tasks::create)
            .with_head(Head::new().title("New task"));
        route.post("/tasks", tasks::store);
        route
            .get("/tasks/{task}/edit", tasks::edit)
            .with_head(Head::new().title("Edit task"));
        route.put("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);
        route.post("/tasks/{task}/completion", completed_tasks::store);
        route.delete("/tasks/{task}/completion", completed_tasks::destroy);
        route
            .get("/settings", settings::show)
            .with_head(Head::new().title("Settings"));
        route.put("/password", passwords::update);
        route.post("/push-subscriptions", push_subscriptions::store);
        route.delete("/push-subscriptions", push_subscriptions::destroy);
        route.post("/test-reminders", test_reminders::store);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
