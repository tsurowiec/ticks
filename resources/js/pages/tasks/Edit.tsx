import { Head } from '@inertiajs/react';

import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';
import type { Task } from '../../types/task';

export default function Edit({ task }: { task: Task }) {
    return (
        <AppLayout>
            <Head title="Edit task" />

            <h1 className="mb-6 text-lg font-medium">Edit task</h1>

            <TaskForm task={task} />
        </AppLayout>
    );
}
