import type { Task } from './types/task';

const DAY_MS = 24 * 60 * 60 * 1000;
const SOON_DAYS = 9;

export type TaskTab = 'soon' | 'later' | 'someday' | 'countdowns';

export interface TaskGroup {
    label: string | null;
    isOverdue: boolean;
    tasks: Task[];
}

/**
 * Split tasks sorted by due date into tabs, grouped by day. Soon holds overdue tasks and the next nine days, Later the
 * days after that, and Someday the tasks without a due date. Countdowns appear in both
 * their day's tab and Countdowns, until they have passed.
 */
export function groupTasks(tasks: Task[], now = new Date()): Record<TaskTab, TaskGroup[]> {
    const tabs: Record<TaskTab, TaskGroup[]> = { soon: [], later: [], someday: [], countdowns: [] };

    for (const task of tasks) {
        if (isPassedCountdown(task, now)) {
            continue;
        }

        const daysAway = task.due_date ? daysUntil(task.due_date, now) : null;
        const label = task.due_date && daysAway !== null ? groupLabel(task.due_date, daysAway, now) : null;
        const taskTabs: TaskTab[] = task.kind === 'countdown' ? [tabFor(daysAway), 'countdowns'] : [tabFor(daysAway)];

        for (const tab of taskTabs) {
            const group = tabs[tab].at(-1);

            if (group?.label === label) {
                group.tasks.push(task);
            } else {
                tabs[tab].push({ label, isOverdue: daysAway !== null && daysAway < 0, tasks: [task] });
            }
        }
    }

    return tabs;
}

export function daysUntil(date: string, now = new Date()) {
    const today = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate());

    return (parseDate(date).getTime() - today) / DAY_MS;
}

function isPassedCountdown({ kind, due_date: date }: Task, now = new Date()) {
    return kind === 'countdown' && date !== null && daysUntil(date, now) < 0;
}

/** How many full intervals lie between a repeating countdown's base date and its due date, such as an age. */
export function intervalsSinceBase({ base_date, due_date, repeat_every: every, repeat_unit: unit }: Task) {
    if (!base_date || !due_date || !every || !unit) {
        return null;
    }

    const base = parseDate(base_date);
    const due = parseDate(due_date);

    if (unit === 'days' || unit === 'weeks') {
        return Math.floor((due.getTime() - base.getTime()) / DAY_MS / (unit === 'weeks' ? every * 7 : every));
    }

    const months = (due.getUTCFullYear() - base.getUTCFullYear()) * 12 + due.getUTCMonth() - base.getUTCMonth();
    const isLastDayOfMonth = new Date(due.getTime() + DAY_MS).getUTCDate() === 1;
    const isFullMonth = due.getUTCDate() >= base.getUTCDate() || isLastDayOfMonth;

    return Math.floor((isFullMonth ? months : months - 1) / (unit === 'years' ? every * 12 : every));
}

/** The year is left out when it is the current one. */
export function formatDate(date: string, now = new Date()) {
    const day = parseDate(date);

    return day.toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'short',
        year: day.getUTCFullYear() === now.getFullYear() ? undefined : 'numeric',
        timeZone: 'UTC',
    });
}

function tabFor(daysAway: number | null): TaskTab {
    if (daysAway === null) {
        return 'someday';
    }

    return daysAway < SOON_DAYS ? 'soon' : 'later';
}

function groupLabel(date: string, daysAway: number, now: Date) {
    return daysAway < 0 ? 'Overdue' : `${dayName(date, daysAway)}, ${formatDate(date, now)}`;
}

function dayName(date: string, daysAway: number) {
    if (daysAway === 0) {
        return 'Today';
    }

    if (daysAway === 1) {
        return 'Tomorrow';
    }

    return parseDate(date).toLocaleDateString('en-GB', { weekday: 'long', timeZone: 'UTC' });
}

function parseDate(date: string) {
    return new Date(`${date}T00:00:00Z`);
}

export function completedToday(tasks: Task[], now = new Date()) {
    return tasks.filter(
        (task) => task.completed_at && new Date(task.completed_at).toDateString() === now.toDateString(),
    );
}
