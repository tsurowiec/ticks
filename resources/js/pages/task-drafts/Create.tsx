import { Form, Head } from '@inertiajs/react';

import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';
import { localToday } from '../../localToday';

export default function Create() {
    return (
        <AppLayout>
            <Head title="Magic add" />

            <h1 className="mb-6 text-lg font-medium">Magic add</h1>

            <Form
                action="/task-drafts"
                method="post"
                transform={(data) => ({ ...data, today: localToday() })}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field name="text" label="Describe your task" error={errors.text ?? errors.today}>
                            {(control) => (
                                <textarea
                                    {...control}
                                    rows={5}
                                    maxLength={2000}
                                    placeholder="Water the plants every 2 weeks starting Monday"
                                    required
                                    autoFocus
                                />
                            )}
                        </Field>

                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Your text is sent to Claude (Anthropic). You can check the task before adding it.
                        </p>

                        <button
                            type="submit"
                            disabled={processing}
                            className="min-h-11 rounded-sm bg-[#1b1b18] px-5 py-2 text-sm font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                        >
                            {processing ? 'Thinking...' : 'Create draft'}
                        </button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
