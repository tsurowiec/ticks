# Ticks

Ticks is a personal task app with one-off tasks, repeating tasks and countdowns. It is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Domain

- A `Task` has a `kind`: `task` or `countdown`. Countdowns need a due date and can't be completed by the user; the scheduled `countdowns:advance` command closes passed ones.
- Completing a repeating task creates its next occurrence as a new row linked by `previous_task_id`. Reopening it deletes that row, unless it is already completed.
- Tasks belong to one user. Policies deny access as not found, so other users' tasks return 404.
- The server's day is UTC. The user's own "today" comes from the browser: the frontend groups tasks by day in `resources/js/taskGroups.ts`, and date checks on the server allow a day of difference.
- The search page receives the same tasks as the home page and filters them in the browser as the user types.
- Coming back to the app reloads the page's data when it is over five minutes old (`resources/js/staleRefresh.ts`).
- Magic add (`task_drafts`) sends a note to the `TaskDrafter` agent and flashes the draft to the task form. It never saves a task itself.
- Saving a task whose title doesn't start with an emoji asks the `EmojiPicker` agent for one during the request. If that fails, the title is saved unchanged. Fake `EmojiPicker` in tests that check a saved title.
- The theme (system, light or dark) and tile size (regular or compact) are saved in the browser, not on the user. `app.html` applies them as `data-theme` and `data-tiles` before the page renders, and the `dark:` and `compact:` variants in `app.css` follow them.
- Reminders are push notifications. `reminders:send` runs only at the UTC hours that match Poland's reminder times (`REMINDER_HOURS`, few so that the server can sleep) and queues a `TaskReminder` for each `PushSubscription` (one per browser) whose local 08:00 or 20:00 has passed since its `reminded_at`. The `WebPush` channel encrypts and sends it, and `public/sw.js` shows it.
- There is no registration page. Create users with `laravel user:create`.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/ai/agents/` — AI agents (`TaskDrafter`, `EmojiPicker`).
- `src/notifications/` — Notifications and the web push channel.
- `src/console/` — Console commands and the schedule (`mod.rs`).
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `resources/js/components/` & `resources/js/layouts/` — Shared components and the app layout (navbar, logo, user menu).
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run everything for development: `npm run dev` (server, queue, scheduler and Vite)
- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.
- Set page titles on the route in `src/routes/web.rs` with `.with_head(Head::new().title("..."))`, not with Inertia's `<Head>`. The server appends the app name, and a client-side title would overwrite it.
- Violet is only for the navbar, the logo, the flash message and tabs (home page and `SegmentedControl`, used by the task form and the settings page). Page content stays neutral. Give every new color a `dark:` counterpart.
- The logo exists in four places: `Logo` in `AppLayout.tsx`, and `favicon.svg`, `favicon.ico` and `apple-touch-icon.png` in `public/`. Change them together, and keep the Apple icon a full square because iOS rounds it.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
