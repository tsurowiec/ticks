import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../layouts/AppLayout';
import { completedToday, daysUntil, formatDate, groupTasks, intervalsSinceBase, type TaskTab } from '../taskGroups';
import type { Task } from '../types/task';

const actionClasses =
    'flex size-11 cursor-pointer items-center justify-center rounded-full text-[#706f6c] hover:bg-[#1b1b18]/5 dark:text-[#A1A09A] dark:hover:bg-white/5';

const tabs: { id: TaskTab; label: string; icon: string; empty: string }[] = [
    {
        id: 'soon',
        label: 'Soon',
        icon: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM12 7v5l3 2',
        empty: 'Nothing due in the next 9 days.',
    },
    { id: 'later', label: 'Later', icon: 'M4 6h16v14H4V6ZM4 10h16M8 3v4M16 3v4', empty: 'Nothing due later.' },
    {
        id: 'someday',
        label: 'Someday',
        icon: 'M7 18a4 4 0 0 1-.5-8A6 6 0 0 1 18 9.5a4.3 4.3 0 0 1-.5 8.5H7Z',
        empty: 'No tasks without a due date.',
    },
    {
        id: 'countdowns',
        label: 'Countdowns',
        icon: 'M5 21V4h14l-3 4.5 3 4.5H5',
        empty: 'No countdowns.',
    },
];

// Kept outside the component so the tab survives a trip to the task form...
let lastTab: TaskTab = 'soon';

export default function Home({ tasks, recentlyCompleted }: { tasks: Task[]; recentlyCompleted: Task[] }) {
    const [activeTab, setActiveTab] = useState(lastTab);
    const groupsByTab = groupTasks(tasks);
    const groups = groupsByTab[activeTab];
    const completed = activeTab === 'soon' ? completedToday(recentlyCompleted) : [];

    function selectTab(tab: TaskTab) {
        lastTab = tab;
        setActiveTab(tab);
    }

    return (
        <AppLayout>
            <Head title="Tasks" />

            <h1 className="sr-only">Tasks</h1>

            <div
                role="group"
                aria-label="Show tasks due"
                className="mb-6 grid grid-cols-2 rounded-lg bg-[#1b1b18]/5 p-1 min-[480px]:flex dark:bg-white/10"
            >
                {tabs.map(({ id, label, icon }) => (
                    <button
                        key={id}
                        type="button"
                        aria-pressed={id === activeTab}
                        onClick={() => selectTab(id)}
                        className="flex min-h-11 flex-auto cursor-pointer items-center justify-center gap-1 sm:gap-2 rounded-md text-sm font-medium text-[#706f6c] aria-pressed:bg-white aria-pressed:text-[#1b1b18] aria-pressed:shadow-sm dark:text-[#A1A09A] dark:aria-pressed:bg-[#3E3E3A] dark:aria-pressed:text-[#EDEDEC]"
                    >
                        <Icon path={icon} className="size-4 shrink-0" />
                        {label}
                        <span className="min-w-5 rounded-full bg-[#1b1b18]/10 px-1.5 text-xs leading-5 tabular-nums dark:bg-white/15">
                            {groupsByTab[id].reduce((count, group) => count + group.tasks.length, 0)}
                        </span>
                    </button>
                ))}
            </div>

            {groups.length === 0 ? (
                <p className="py-12 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    {tabs.find(({ id }) => id === activeTab)?.empty}
                </p>
            ) : (
                <div className="flex flex-col gap-6">
                    {groups.map((group) => (
                        <section key={group.label}>
                            {group.label && (
                                <h2
                                    className={`mb-2 text-sm font-medium ${group.isOverdue ? 'text-red-600 dark:text-red-400' : 'text-[#706f6c] dark:text-[#A1A09A]'}`}
                                >
                                    {group.label}
                                </h2>
                            )}
                            <ul className="flex flex-col gap-3">
                                {group.tasks.map((task) => (
                                    <TaskItem key={task.id} task={task} isOverdue={group.isOverdue} />
                                ))}
                            </ul>
                        </section>
                    ))}
                </div>
            )}

            {completed.length > 0 && (
                <section className="mt-6">
                    <h2 className="mb-2 text-sm font-medium text-[#706f6c] dark:text-[#A1A09A]">Completed</h2>
                    <ul className="flex flex-col gap-3">
                        {completed.map((task) => (
                            <CompletedTaskItem key={task.id} task={task} />
                        ))}
                    </ul>
                </section>
            )}
        </AppLayout>
    );
}

function TaskItem({ task, isOverdue }: { task: Task; isOverdue: boolean }) {
    return (
        <li
            className={`flex items-start gap-2 rounded-lg border bg-white px-2 py-4 dark:bg-[#161615] ${
                isOverdue
                    ? 'border-red-500/30 shadow-[0_0_12px] shadow-red-500/20 dark:border-red-400/30 dark:shadow-red-400/20'
                    : 'border-[#e3e3e0] dark:border-[#3E3E3A]'
            }`}
        >
            {task.kind === 'countdown' && task.due_date ? (
                <DaysLeft date={task.due_date} />
            ) : (
                <Link
                    href={`/tasks/${task.id}/completion`}
                    method="post"
                    as="button"
                    aria-label={`Complete ${task.title}`}
                    className={`-my-2 shrink-0 ${actionClasses}`}
                >
                    <span className="size-6 rounded-full border-2 border-current" />
                </Link>
            )}

            <TaskDetails task={task} showsDueDate={isOverdue} />

            <div className="-my-2 flex shrink-0">
                <Link href={`/tasks/${task.id}/edit`} aria-label={`Edit ${task.title}`} className={actionClasses}>
                    <Icon className="size-5" path="M4 20h4L19 9l-4-4L4 16v4ZM13 7l4 4" />
                </Link>
                <Link
                    href={`/tasks/${task.id}`}
                    method="delete"
                    as="button"
                    onBefore={() => window.confirm(`Delete "${task.title}"?`)}
                    aria-label={`Delete ${task.title}`}
                    className={actionClasses}
                >
                    <Icon className="size-5" path="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5" />
                </Link>
            </div>
        </li>
    );
}

function DaysLeft({ date }: { date: string }) {
    const days = daysUntil(date);

    if (days === 0) {
        return <p className="w-11 shrink-0 text-center text-xs leading-6 font-semibold">Today</p>;
    }

    return (
        <p className="min-w-11 shrink-0 text-center">
            <span className="block text-xl leading-6 font-semibold tabular-nums">{days}</span>{' '}
            <span className="block text-xs text-[#706f6c] dark:text-[#A1A09A]">{days === 1 ? 'day' : 'days'}</span>
        </p>
    );
}

function CompletedTaskItem({ task }: { task: Task }) {
    return (
        <li className="flex items-start gap-2 rounded-lg border border-[#e3e3e0] bg-white px-2 py-4 opacity-50 grayscale dark:border-[#3E3E3A] dark:bg-[#161615]">
            <Link
                href={`/tasks/${task.id}/completion`}
                method="delete"
                as="button"
                aria-label={`Reopen ${task.title}`}
                className={`-my-2 shrink-0 ${actionClasses}`}
            >
                <Icon path="M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM8 12.5l3 3 5-6" className="size-7" />
            </Link>

            <TaskDetails task={task} showsDueDate />
        </li>
    );
}

function TaskDetails({ task, showsDueDate }: { task: Task; showsDueDate: boolean }) {
    const details = [showsDueDate && task.due_date && `Due ${formatDate(task.due_date)}`, repeatSummary(task)].filter(
        Boolean,
    );
    const intervals = intervalsSinceBase(task);

    return (
        <div className="flex min-w-0 flex-1 flex-col gap-1 wrap-anywhere">
            <h3 className="font-medium">
                {task.title}
                {intervals !== null && (
                    <span className="ml-2 inline-block rounded-full bg-[#1b1b18]/10 px-2 text-sm leading-6 tabular-nums dark:bg-white/15">
                        {intervals}
                    </span>
                )}
            </h3>

            {details.length > 0 && <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">{details.join(' · ')}</p>}

            {task.description && <p className="text-sm whitespace-pre-line">{task.description}</p>}

            {task.link && (
                <a
                    href={task.link}
                    target="_blank"
                    rel="noreferrer"
                    className="truncate py-1 text-sm underline underline-offset-4"
                >
                    {task.link.replace(/^https?:\/\//i, '')}
                </a>
            )}
        </div>
    );
}

function Icon({ path, className }: { path: string; className: string }) {
    return (
        <svg
            viewBox="0 0 24 24"
            aria-hidden="true"
            className={className}
            fill="none"
            stroke="currentColor"
            strokeWidth="1.75"
            strokeLinecap="round"
            strokeLinejoin="round"
        >
            <path d={path} />
        </svg>
    );
}

function repeatSummary({ kind, repeat_every: every, repeat_unit: unit, occurrence, count }: Task) {
    if (!every || !unit) {
        return null;
    }

    const interval = every === 1 ? `Every ${unit.slice(0, -1)}` : `Every ${every} ${unit}`;

    if (kind === 'countdown' && count === null) {
        return interval;
    }

    return `${interval} · ${occurrence}/${count ?? '∞'}`;
}
