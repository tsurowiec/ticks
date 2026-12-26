import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { localToday } from '../localToday';
import type { Task, TaskDraft } from '../types/task';
import Field from './Field';
import SegmentedControl from './SegmentedControl';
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
    const [repeatEvery, setRepeatEvery] = useState(String(initial?.repeat_every ?? 1));
    const [repeatFrom, setRepeatFrom] = useState<string>(initial?.repeat_from ?? 'due_date');
    const isCountdown = kind === 'countdown';
    const intervalLabel =
        Number(repeatEvery) === 1 ? `Every ${repeatUnit.slice(0, -1)}` : `Every ${repeatEvery || 'x'} ${repeatUnit}`;

    return (
        <Form
            action={task ? `/tasks/${task.id}` : '/tasks'}
            method={task ? 'put' : 'post'}
            transform={(data) => ({ ...data, is_muted: data.is_muted === 'on' })}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <SegmentedControl name="kind" legend="Type" options={kinds} value={kind} onChange={setKind} />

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
                            <Field name="repeat_every" label={intervalLabel} error={errors.repeat_every}>
                                {(control) => (
                                    <input
                                        {...control}
                                        type="number"
                                        inputMode="numeric"
                                        min={1}
                                        max={999}
                                        value={repeatEvery}
                                        onChange={(event) => setRepeatEvery(event.target.value)}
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

                    <label className="flex min-h-11 cursor-pointer items-center gap-2 text-sm font-medium">
                        <input
                            type="checkbox"
                            name="is_muted"
                            defaultChecked={task?.is_muted}
                            className="size-4 accent-[#1b1b18] dark:accent-[#EDEDEC]"
                        />
                        Mute notifications
                    </label>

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
