import { Link } from '@inertiajs/react';
import { useId, useState, type PointerEvent } from 'react';

import AppLayout from '../layouts/AppLayout';
import { playCompleteSound, playReopenSound } from '../sounds';
import { completedToday, daysUntil, formatDate, groupTasks, intervalsSinceBase, type TaskTab } from '../taskGroups';
import type { Task } from '../types/task';

const actionClasses =
    'flex size-11 compact:size-9 cursor-pointer items-center justify-center rounded-full text-[#706f6c] hover:bg-[#1b1b18]/5 dark:text-[#A1A09A] dark:hover:bg-white/5';

const detailIconClasses =
    '-mx-1.25 -my-2 flex h-9 w-6 items-center justify-center rounded-full hover:text-[#1b1b18] dark:hover:text-white';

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
            <h1 className="sr-only">Tasks</h1>

            <div
                role="group"
                aria-label="Show tasks due"
                className="mb-6 flex rounded-lg bg-violet-100 p-1 dark:bg-white/10"
            >
                {tabs.map(({ id, label, icon }) => (
                    <button
                        key={id}
                        type="button"
                        aria-pressed={id === activeTab}
                        onClick={() => selectTab(id)}
                        className="relative flex min-h-11 flex-1 cursor-pointer items-center justify-center gap-1.5 min-[480px]:flex-auto sm:gap-2 rounded-md text-sm font-medium text-violet-950/70 aria-pressed:bg-white aria-pressed:text-violet-800 aria-pressed:shadow-sm dark:text-[#A1A09A] dark:aria-pressed:bg-[#3E3E3A] dark:aria-pressed:text-[#EDEDEC]"
                    >
                        <Icon path={icon} className="size-5 shrink-0 min-[480px]:size-4" />
                        <span className="sr-only min-[480px]:not-sr-only">{label}</span>
                        <span className="min-w-5 rounded-full bg-violet-200 px-1.5 text-xs leading-5 tabular-nums dark:bg-white/15">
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
                            <ul className="flex flex-col gap-3 compact:gap-1">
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
                    <ul className="flex flex-col gap-3 compact:gap-1">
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
            className={`group relative rounded-lg border bg-white compact:border-0 dark:bg-[#161615] ${
                isOverdue
                    ? 'border-red-500/30 shadow-[0_0_12px] shadow-red-500/20 dark:border-red-400/30 dark:shadow-red-400/20 compact:text-red-600 compact:shadow-none dark:compact:text-red-400'
                    : 'border-[#e3e3e0] dark:border-[#3E3E3A]'
            }`}
        >
            {/* On touch this row scrolls sideways, so swiping left uncovers the Delete button... */}
            <div className="flex snap-x snap-mandatory overflow-x-auto overscroll-x-contain rounded-[inherit] [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
                <div className="flex w-full shrink-0 snap-start items-center gap-2 px-2 py-2.5 compact:py-1.5">
                    {task.kind === 'countdown' && task.due_date ? (
                        <DaysLeft date={task.due_date} />
                    ) : (
                        <Link
                            href={`/tasks/${task.id}/completion`}
                            method="post"
                            as="button"
                            onClick={playCompleteSound}
                            aria-label={`Complete ${task.title}`}
                            className={`-my-2 shrink-0 ${actionClasses}`}
                        >
                            <span className="size-6 rounded-full border-2 border-current" />
                        </Link>
                    )}

                    <TaskDetails task={task} showsDueDate={isOverdue} isEditable />

                    <Link
                        href={`/tasks/${task.id}`}
                        method="delete"
                        as="button"
                        onBefore={() => window.confirm(`Delete "${task.title}"?`)}
                        aria-label={`Delete ${task.title}`}
                        className={`-my-2 shrink-0 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:hidden ${actionClasses}`}
                    >
                        <Icon className="size-5" path="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5" />
                    </Link>
                </div>

                <Link
                    href={`/tasks/${task.id}`}
                    method="delete"
                    as="button"
                    aria-label={`Delete ${task.title}`}
                    className="hidden w-24 shrink-0 cursor-pointer snap-end items-center justify-center bg-red-600 text-sm font-medium text-white pointer-coarse:flex"
                >
                    Delete
                </Link>
            </div>
        </li>
    );
}

function DaysLeft({ date }: { date: string }) {
    const days = daysUntil(date);

    if (days === 0) {
        return <p className="w-11 compact:w-9 shrink-0 text-center text-xs leading-6 font-semibold">Today</p>;
    }

    return (
        <p className="min-w-11 shrink-0 text-center compact:-my-0.5 compact:min-w-9">
            <span className="block text-lg leading-5 compact:text-sm compact:leading-4 font-semibold tabular-nums">
                {days}
            </span>{' '}
            <span className="block text-xs leading-4 compact:text-[10px] compact:leading-3 text-[#706f6c] dark:text-[#A1A09A]">
                {days === 1 ? 'day' : 'days'}
            </span>
        </p>
    );
}

function CompletedTaskItem({ task }: { task: Task }) {
    return (
        <li className="flex items-center gap-2 rounded-lg border border-[#e3e3e0] bg-white px-2 py-2.5 compact:border-0 compact:py-1.5 relative opacity-50 grayscale has-[[role=tooltip]]:z-10 has-[[role=tooltip]]:opacity-100 dark:border-[#3E3E3A] dark:bg-[#161615]">
            <Link
                href={`/tasks/${task.id}/completion`}
                method="delete"
                as="button"
                onClick={playReopenSound}
                aria-label={`Reopen ${task.title}`}
                className={`-my-2 shrink-0 ${actionClasses}`}
            >
                <Icon path="M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM8 12.5l3 3 5-6" className="size-7" />
            </Link>

            <TaskDetails task={task} showsDueDate />
        </li>
    );
}

function TaskDetails({
    task,
    showsDueDate,
    isEditable = false,
}: {
    task: Task;
    showsDueDate: boolean;
    isEditable?: boolean;
}) {
    const dueDate = showsDueDate && task.due_date ? formatDate(task.due_date) : null;
    const interval = repeatInterval(task);
    const progress = repeatProgress(task);
    const intervals = intervalsSinceBase(task);

    return (
        <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-2.5 wrap-anywhere">
            <h3 className="font-medium">
                {isEditable ? (
                    <Link
                        href={`/tasks/${task.id}/edit`}
                        aria-label={`Edit ${task.title}`}
                        className="-my-2 inline-block py-2 hover:text-blue-600 dark:hover:text-blue-400"
                    >
                        {task.title}
                    </Link>
                ) : (
                    task.title
                )}
                {intervals !== null && (
                    <span className="ml-2.5 inline-block rounded-full bg-[#1b1b18]/10 px-1.5 text-xs leading-5 tabular-nums dark:bg-white/15">
                        {intervals}
                    </span>
                )}
            </h3>

            {(dueDate || interval || task.link || task.description || task.is_muted) && (
                <div className="flex min-h-5 flex-wrap items-center gap-x-2.5 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    {dueDate && <span>{dueDate}</span>}

                    {interval && (
                        <DetailTooltip
                            label={`Repeat of ${task.title}`}
                            icon="M17 2l4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3"
                            text={interval}
                        />
                    )}

                    {progress && <span className="tabular-nums">{progress}</span>}

                    {task.link && (
                        <a
                            href={task.link}
                            target="_blank"
                            rel="noreferrer"
                            title={task.link}
                            aria-label={`Open link for ${task.title}`}
                            className={detailIconClasses}
                        >
                            <Icon className="size-3.5" path="M14 4h6v6M20 4l-9 9M18 14v6H4V6h6" />
                        </a>
                    )}

                    {task.description && (
                        <DetailTooltip
                            label={`Description of ${task.title}`}
                            icon="M5 6h14M5 12h14M5 18h8"
                            text={task.description}
                        />
                    )}

                    {task.is_muted && (
                        <DetailTooltip
                            label={`Notifications of ${task.title}`}
                            icon="M10.3 21a2 2 0 0 0 3.4 0M17 17H4c1.5-1.5 2-3.5 2-9M8.7 3A6 6 0 0 1 18 8c0 2.7.5 4.6 1.2 6M3 3l18 18"
                            text="Notifications muted"
                        />
                    )}
                </div>
            )}
        </div>
    );
}

function DetailTooltip({ label, icon, text }: { label: string; icon: string; text: string }) {
    const [isOpen, setIsOpen] = useState(false);
    const id = useId();

    // Touch has no hover, so a tap toggles the tooltip instead...
    function hover(event: PointerEvent, open: boolean) {
        if (event.pointerType === 'mouse') {
            setIsOpen(open);
        }
    }

    return (
        <span onPointerEnter={(event) => hover(event, true)} onPointerLeave={(event) => hover(event, false)}>
            <button
                type="button"
                tabIndex={0}
                aria-label={label}
                aria-expanded={isOpen}
                aria-describedby={isOpen ? id : undefined}
                onClick={() => setIsOpen(!isOpen)}
                onBlur={() => setIsOpen(false)}
                onKeyDown={(event) => event.key === 'Escape' && setIsOpen(false)}
                className={`cursor-pointer ${detailIconClasses}`}
            >
                <Icon className="size-3.5" path={icon} />
            </button>
            {isOpen && (
                <span
                    id={id}
                    role="tooltip"
                    ref={keepInsideTile}
                    className="absolute z-10 max-h-60 w-max max-w-[calc(100%-1rem)] overflow-y-auto rounded-lg bg-[#1b1b18] px-3 py-2 text-sm whitespace-pre-line text-white shadow-lg dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                >
                    {text}
                </span>
            )}
        </span>
    );
}

/** Opens at the icon, moved left when it would stick out of the tile. */
function keepInsideTile(tooltip: HTMLElement | null) {
    if (tooltip?.offsetParent) {
        const furthestLeft = tooltip.offsetParent.clientWidth - tooltip.offsetWidth - 8;
        tooltip.style.left = `${Math.min(tooltip.offsetLeft, furthestLeft)}px`;
    }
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

function repeatInterval({ repeat_every: every, repeat_unit: unit }: Task) {
    if (!every || !unit) {
        return null;
    }

    return every === 1 ? `Every ${unit.slice(0, -1)}` : `Every ${every} ${unit}`;
}

function repeatProgress({ kind, repeat_unit: unit, occurrence, count }: Task) {
    if (!unit || (kind === 'countdown' && count === null)) {
        return null;
    }

    return `${occurrence}/${count ?? '∞'}`;
}
