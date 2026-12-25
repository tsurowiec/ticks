import { Head, usePage } from '@inertiajs/react';
import { useState } from 'react';

import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';
import type { TaskDraft } from '../../types/task';

export default function Create() {
    const { flash } = usePage();
    // The flash is gone after a failed save, so keep the draft the page opened with...
    const [draft] = useState(flash.draft as TaskDraft | undefined);

    return (
        <AppLayout>
            <Head title="New task" />

            <h1 className="mb-6 text-lg font-medium">New task</h1>

            <TaskForm draft={draft} />
        </AppLayout>
    );
}
