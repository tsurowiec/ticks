import type { Task } from './types/task';

const DAY_MS = 24 * 60 * 60 * 1000;
const SOON_DAYS = 9;

export type TaskTab = 'soon' | 'later' | 'someday';

export interface TaskGroup {
    label: string | null;
    isOverdue: boolean;
    tasks: Task[];
}

/**
 * Split tasks sorted by due date into tabs, grouped by day. Soon holds overdue tasks and the next nine days, Later the
 * days after that, and Someday the tasks without a due date.
 */
export function groupTasks(tasks: Task[], now = new Date()): Record<TaskTab, TaskGroup[]> {
    const today = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate());
    const tabs: Record<TaskTab, TaskGroup[]> = { soon: [], later: [], someday: [] };

    for (const task of tasks) {
        const daysAway = task.due_date ? (parseDate(task.due_date).getTime() - today) / DAY_MS : null;
        const label = task.due_date && daysAway !== null ? groupLabel(task.due_date, daysAway) : null;
        const groups = tabs[tabFor(daysAway)];
        const group = groups.at(-1);

        if (group?.label === label) {
            group.tasks.push(task);
        } else {
            groups.push({ label, isOverdue: daysAway !== null && daysAway < 0, tasks: [task] });
        }
    }

    return tabs;
}

export function formatDate(date: string) {
    return parseDate(date).toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone: 'UTC',
    });
}

function tabFor(daysAway: number | null): TaskTab {
    if (daysAway === null) {
        return 'someday';
    }

    return daysAway < SOON_DAYS ? 'soon' : 'later';
}

function groupLabel(date: string, daysAway: number) {
    return daysAway < 0 ? 'Overdue' : `${dayName(date, daysAway)}, ${formatDate(date)}`;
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
