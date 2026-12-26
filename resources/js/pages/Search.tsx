import { useRemember } from '@inertiajs/react';

import Field from '../components/Field';
import TaskList from '../components/TaskList';
import AppLayout from '../layouts/AppLayout';
import { completedToday, groupTasks } from '../taskGroups';
import type { Task } from '../types/task';

export default function Search({ tasks, recentlyCompleted }: { tasks: Task[]; recentlyCompleted: Task[] }) {
    // Remembered so that going back from the task form keeps the results...
    const [query, setQuery] = useRemember('', 'search');
    const words = normalize(query).split(/\s+/).filter(Boolean);

    const { soon, later, someday } = groupTasks(search(tasks, words));
    const groups = [...soon, ...later, ...someday.map((group) => ({ ...group, label: 'Someday' }))];
    const completed = search(completedToday(recentlyCompleted), words);
    const hasResults = groups.length > 0 || completed.length > 0;

    return (
        <AppLayout>
            <h1 className="sr-only">Search</h1>

            <div role="search" className="mb-6">
                <Field name="query" label="Search tasks">
                    {(control) => (
                        <input
                            {...control}
                            type="search"
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                            autoComplete="off"
                            autoFocus
                        />
                    )}
                </Field>
            </div>

            <p role="status" className="text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                {words.length > 0 && !hasResults && 'No matching tasks.'}
            </p>

            <TaskList groups={groups} completed={completed} />
        </AppLayout>
    );
}

/** Tasks with every word in their title or description, or none before anything is typed. */
function search(tasks: Task[], words: string[]) {
    if (words.length === 0) {
        return [];
    }

    return tasks.filter(({ title, description }) => {
        const text = normalize(`${title} ${description ?? ''}`);

        return words.every((word) => text.includes(word));
    });
}

/** Ignores case and accents. Unlike other Polish letters, "ł" doesn't decompose into a letter and an accent. */
function normalize(text: string) {
    return text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replaceAll('ł', 'l');
}
