import { Head } from '@inertiajs/react';

import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <Head title="New task" />

            <h1 className="mb-6 text-lg font-medium">New task</h1>

            <TaskForm />
        </AppLayout>
    );
}
