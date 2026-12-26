<p align="center"><img src="public/favicon.svg" width="96" alt=""></p>

<h1 align="center">Ticks</h1>

A personal task app for one-off tasks, repeating tasks and countdowns, built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React and Tailwind.

## Features

- **Tasks** with an optional due date, link and description.
- **Repeating tasks** every few days, weeks, months or years, counted from the due date or from the day you completed the last one, forever or a set number of times.
- **Countdowns** to dates such as birthdays and holidays. They can repeat, and with a base date they show how many intervals have passed, such as an age. A scheduled command replaces passed countdowns with their next occurrence.
- **Magic add** turns a short note in English or Polish into a task draft, using Claude. You check the draft before it is saved.
- **Emojis**: when a title doesn't start with an emoji, Claude picks one as you save. If that fails, the title is saved as it is.
- **Tabs** for what is due soon (overdue and the next 9 days), later and someday, plus all countdowns.
- **Reminders** as push notifications for open tasks: the day before at 20:00, and on the day at 08:00 and 20:00, in each device's timezone. The schedule in `src/console/mod.rs` only runs at the hours that match Poland, so devices in other timezones get them late or not at all. Countdowns also get one a week before at 20:00, but none on the evening of the day itself. Turn them on in Settings, on each device, where you can also send a test notification, and mute single tasks in the task form.
- **Settings** to change your password and to choose a light, dark or system theme and regular or compact tiles for each device.

## Requirements

- Rust 1.99 or newer
- Node.js 22.18, 24.11, or 26 and newer
- PostgreSQL
- OpenSSL development files, to build the push notification encryption
- Optional: the `laravel` CLI. Without it, replace `laravel <command>` with `cargo run -- <command>`.

## Setup

1. Create the database and install the frontend dependencies:

    ```sh
    createdb ticks_db
    npm install
    cp .env.example .env
    ```

2. Edit `.env`:

    | Variable | Value |
    | --- | --- |
    | `APP_NAME` | `Ticks`, shown in the navbar and page titles |
    | `DATABASE_URL` | Your PostgreSQL connection |
    | `ANTHROPIC_API_KEY` | Only needed for magic add and automatic emojis |
    | `VAPID_PRIVATE_KEY` | Only needed for reminders. Generate it with `laravel vapid:key`. If you change it, turn reminders on again on every device |
    | `VAPID_SUBJECT` | Only needed for reminders. A contact for the push services, such as `mailto:you@example.com`. Apple rejects reminders without a valid one |

3. Generate the app key, run the migrations and create your user. There is no sign-up page, so users are always created this way:

    ```sh
    laravel key:generate
    laravel migrate
    laravel user:create
    ```

4. Start the server, queue worker, scheduler and Vite together, then open <http://localhost:8000>:

    ```sh
    npm run dev
    ```

## Tests and checks

CI runs these on every pull request and push to `main`:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

Tests use their own copies of the database in `DATABASE_URL`, so PostgreSQL must be running and the database user must be allowed to create databases.

## Production

Build the frontend with `npm run build`, and keep `laravel schedule:work` and `laravel queue:work` running. The scheduler moves passed countdowns on and queues the reminders, and the queue worker sends them.

Browsers only allow push notifications over HTTPS (or on `localhost`). On an iPhone or iPad, add Ticks to the Home Screen first and turn reminders on from there.

## License

[MIT](LICENSE.md)
