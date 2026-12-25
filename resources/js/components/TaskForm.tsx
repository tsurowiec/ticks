import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { localToday } from '../localToday';
import type { Task, TaskDraft } from '../types/task';
import Field from './Field';
import Select from './Select';

const kinds: { value: Task['kind']; label: string }[] = [
    { value: 'task', label: 'Task' },
    { value: 'countdown', label: 'Countdown' },
];

export default function TaskForm({ task, draft }: { task?: Task; draft?: TaskDraft }) {
    const initial = task ?? draft;
    const [kind, setKind] = useState<Task['kind']>(initial?.kind ?? 'task');
    const [dueDate, setDueDate] = useState(initial?.due_date ?? '');
    const [repeatUnit, setRepeatUnit] = useState<string>(initial?.repeat_unit ?? '');
    const [repeatFrom, setRepeatFrom] = useState<string>(initial?.repeat_from ?? 'due_date');
    const isCountdown = kind === 'countdown';

    return (
        <Form
            action={task ? `/tasks/${task.id}` : '/tasks'}
            method={task ? 'put' : 'post'}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <fieldset className="flex rounded-lg bg-[#1b1b18]/5 p-1 dark:bg-white/10">
                        <legend className="sr-only">Type</legend>
                        {kinds.map(({ value, label }) => (
                            <label
                                key={value}
                                className="flex min-h-11 flex-1 cursor-pointer items-center justify-center rounded-md text-sm font-medium text-[#706f6c] has-checked:bg-white has-checked:text-[#1b1b18] has-checked:shadow-sm has-focus-visible:outline-2 dark:text-[#A1A09A] dark:has-checked:bg-[#3E3E3A] dark:has-checked:text-[#EDEDEC]"
                            >
                                <input
                                    type="radio"
                                    name="kind"
                                    value={value}
                                    checked={kind === value}
                                    onChange={() => setKind(value)}
                                    className="sr-only"
                                />
                                {label}
                            </label>
                        ))}
                    </fieldset>

                    <Field name="title" label="Title" error={errors.title}>
                        {(control) => (
                            <input
                                {...control}
                                type="text"
                                defaultValue={initial?.title}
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
                                value={dueDate}
                                onChange={(event) => setDueDate(event.target.value)}
                                min={isCountdown ? localToday() : undefined}
                                required={isCountdown || (repeatUnit !== '' && repeatFrom === 'due_date')}
                            />
                        )}
                    </Field>

                    <Field name="link" label="Link" error={errors.link}>
                        {(control) => (
                            <input
                                {...control}
                                type="url"
                                defaultValue={initial?.link ?? ''}
                                maxLength={2048}
                                placeholder="https://example.com"
                            />
                        )}
                    </Field>

                    <Field name="description" label="Description" error={errors.description}>
                        {(control) => (
                            <textarea
                                {...control}
                                defaultValue={initial?.description ?? ''}
                                rows={4}
                                maxLength={10000}
                            />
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
                                        defaultValue={initial?.repeat_every ?? 1}
                                        required
                                    />
                                )}
                            </Field>
                        )}
                    </div>

                    {repeatUnit && (
                        <>
                            {isCountdown ? (
                                <Field
                                    name="base_date"
                                    label="Base date (optional, e.g. date of birth)"
                                    error={errors.base_date}
                                >
                                    {(control) => (
                                        <input
                                            {...control}
                                            type="date"
                                            defaultValue={initial?.base_date ?? ''}
                                            max={dueDate || undefined}
                                        />
                                    )}
                                </Field>
                            ) : (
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
                            )}

                            <Field name="count" label="Count" error={errors.count}>
                                {(control) => (
                                    <input
                                        {...control}
                                        type="number"
                                        inputMode="numeric"
                                        min={task?.repeat_unit ? task.occurrence : 1}
                                        defaultValue={initial?.count ?? ''}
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
                        {processing ? 'Saving...' : `${task ? 'Save' : 'Add'} ${kind}`}
                    </button>
                </>
            )}
        </Form>
    );
}
