export interface Task {
    id: number;
    kind: 'task' | 'countdown';
    title: string;
    due_date: string | null;
    base_date: string | null;
    link: string | null;
    description: string | null;
    repeat_every: number | null;
    repeat_unit: 'days' | 'weeks' | 'months' | 'years' | null;
    repeat_from: 'due_date' | 'completed_date' | null;
    /** How many times the task repeats in total, or null to repeat forever. */
    count: number | null;
    occurrence: number;
    is_muted: boolean;
    completed_at: string | null;
}

/** Values suggested by magic add, before the task is saved. */
export type TaskDraft = Pick<
    Task,
    | 'kind'
    | 'title'
    | 'due_date'
    | 'base_date'
    | 'link'
    | 'description'
    | 'repeat_every'
    | 'repeat_unit'
    | 'repeat_from'
    | 'count'
>;
