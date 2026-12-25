use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{home, sessions, tasks};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.get("/tasks/create", tasks::create);
        route.post("/tasks", tasks::store);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
