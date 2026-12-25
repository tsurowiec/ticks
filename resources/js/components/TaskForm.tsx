import { Form } from '@inertiajs/react';
import { useState } from 'react';

import type { Task } from '../types/task';
import Field from './Field';
import Select from './Select';

export default function TaskForm({ task }: { task?: Task }) {
    const [repeatUnit, setRepeatUnit] = useState<string>(task?.repeat_unit ?? '');
    const [repeatFrom, setRepeatFrom] = useState<string>(task?.repeat_from ?? 'due_date');

    return (
        <Form
            action={task ? `/tasks/${task.id}` : '/tasks'}
            method={task ? 'put' : 'post'}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <Field name="title" label="Title" error={errors.title}>
                        {(control) => (
                            <input
                                {...control}
                                type="text"
                                defaultValue={task?.title}
                                maxLength={255}
                                required
                                autoFocus={!task}
                            />
                        )}
                    </Field>

                    <Field name="due_date" label="Due date" error={errors.due_date}>
                        {(control) => (
                            <input
                                {...control}
                                type="date"
                                defaultValue={task?.due_date ?? ''}
                                required={repeatUnit !== '' && repeatFrom === 'due_date'}
                            />
                        )}
                    </Field>

                    <Field name="link" label="Link" error={errors.link}>
                        {(control) => (
                            <input
                                {...control}
                                type="url"
                                defaultValue={task?.link ?? ''}
                                maxLength={2048}
                                placeholder="https://example.com"
                            />
                        )}
                    </Field>

                    <Field name="description" label="Description" error={errors.description}>
                        {(control) => (
                            <textarea {...control} defaultValue={task?.description ?? ''} rows={4} maxLength={10000} />
                        )}
                    </Field>

                    <div className="flex gap-4">
                        <Field name="repeat_unit" label="Interval" error={errors.repeat_unit}>
                            {(control) => (
                                <Select
                                    {...control}
                                    value={repeatUnit}
                                    onChange={(event) => setRepeatUnit(event.target.value)}
                                >
                                    <option value="">Never</option>
                                    <option value="days">Days</option>
                                    <option value="weeks">Weeks</option>
                                    <option value="months">Months</option>
                                    <option value="years">Years</option>
                                </Select>
                            )}
                        </Field>

                        {repeatUnit && (
                            <Field name="repeat_every" label={`Every x ${repeatUnit}`} error={errors.repeat_every}>
                                {(control) => (
                                    <input
                                        {...control}
                                        type="number"
                                        inputMode="numeric"
                                        min={1}
                                        max={999}
                                        defaultValue={task?.repeat_every ?? 1}
                                        required
                                    />
                                )}
                            </Field>
                        )}
                    </div>

                    {repeatUnit && (
                        <>
                            <Field name="repeat_from" label="Next due date" error={errors.repeat_from}>
                                {(control) => (
                                    <Select
                                        {...control}
                                        value={repeatFrom}
                                        onChange={(event) => setRepeatFrom(event.target.value)}
                                    >
                                        <option value="due_date">From due date</option>
                                        <option value="completed_date">From completed date</option>
                                    </Select>
                                )}
                            </Field>

                            <Field name="count" label="Count" error={errors.count}>
                                {(control) => (
                                    <input
                                        {...control}
                                        type="number"
                                        inputMode="numeric"
                                        min={task?.repeat_unit ? task.occurrence : 1}
                                        defaultValue={task?.count ?? ''}
                                        placeholder="Forever"
                                    />
                                )}
                            </Field>
                        </>
                    )}

                    <button
                        type="submit"
                        disabled={processing}
                        className="min-h-11 rounded-sm bg-[#1b1b18] px-5 py-2 text-sm font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                    >
                        {processing ? 'Saving...' : task ? 'Save task' : 'Add task'}
                    </button>
                </>
            )}
        </Form>
    );
}
