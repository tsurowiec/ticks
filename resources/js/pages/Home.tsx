import { useState } from 'react';

import Icon from '../components/Icon';
import TaskList from '../components/TaskList';
import AppLayout from '../layouts/AppLayout';
import { completedToday, groupTasks, type TaskTab } from '../taskGroups';
import type { Task } from '../types/task';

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

            {groups.length === 0 && (
                <p className="py-12 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    {tabs.find(({ id }) => id === activeTab)?.empty}
                </p>
            )}

            <TaskList groups={groups} completed={completed} />
        </AppLayout>
    );
}
