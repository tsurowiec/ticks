import type { ReactNode } from 'react';

interface ControlProps {
    id: string;
    name: string;
    className: string;
    'aria-invalid': boolean;
    'aria-describedby': string | undefined;
}

interface Props {
    name: string;
    label: string;
    error?: string;
    children: (control: ControlProps) => ReactNode;
}

export default function Field({ name, label, error, children }: Props) {
    const errorId = `${name}-error`;

    return (
        <div className="flex min-w-0 flex-1 flex-col gap-1.5">
            <label htmlFor={name} className="text-sm font-medium">
                {label}
            </label>
            {children({
                id: name,
                name,
                className:
                    'min-h-11 w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-base focus:border-[#1b1b18] focus:outline-none dark:border-[#3E3E3A] dark:bg-[#0a0a0a] dark:focus:border-[#EDEDEC]',
                'aria-invalid': Boolean(error),
                'aria-describedby': error ? errorId : undefined,
            })}
            {error && (
                <p id={errorId} role="alert" className="text-sm text-red-600 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}
