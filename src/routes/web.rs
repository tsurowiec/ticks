use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{completed_tasks, home, sessions, task_drafts, tasks};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.get("/task-drafts/create", task_drafts::create);
        route.post("/task-drafts", task_drafts::store);
        route.get("/tasks/create", tasks::create);
        route.post("/tasks", tasks::store);
        route.get("/tasks/{task}/edit", tasks::edit);
        route.put("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);
        route.post("/tasks/{task}/completion", completed_tasks::store);
        route.delete("/tasks/{task}/completion", completed_tasks::destroy);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
