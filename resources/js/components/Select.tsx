import type { ComponentProps } from 'react';

export default function Select({ className = '', ...props }: ComponentProps<'select'>) {
    return (
        <div className="relative">
            <select {...props} className={`${className} h-11 appearance-none pr-10`} />
            <svg
                viewBox="0 0 24 24"
                aria-hidden="true"
                className="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
            >
                <path d="m6 9 6 6 6-6" />
            </svg>
        </div>
    );
}
