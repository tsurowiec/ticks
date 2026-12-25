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
    completed_at: string | null;
}
