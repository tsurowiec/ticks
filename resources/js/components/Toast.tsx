import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

const VISIBLE_MS = 3000;

export default function Toast() {
    const [toast, setToast] = useState<{ id: number; message: string } | null>(null);

    useEffect(
        () =>
            router.on('flash', ({ detail: { flash } }) => {
                if (typeof flash.toast === 'string') {
                    const message = flash.toast;

                    setToast((previous) => ({ id: (previous?.id ?? 0) + 1, message }));
                }
            }),
        [],
    );

    useEffect(() => {
        if (!toast) {
            return;
        }

        const timer = setTimeout(() => setToast(null), VISIBLE_MS);

        return () => clearTimeout(timer);
    }, [toast]);

    return (
        <div role="status" className="pointer-events-none fixed inset-x-0 bottom-6 z-20 flex justify-center px-4">
            {toast && (
                <p
                    key={toast.id}
                    className="relative max-w-[542px] overflow-hidden rounded-lg bg-violet-600 px-4 py-3 text-sm text-white shadow-lg dark:bg-violet-400 dark:text-violet-950"
                >
                    <span
                        aria-hidden="true"
                        style={{ animationDuration: `${VISIBLE_MS}ms` }}
                        className="absolute inset-0 origin-left animate-fill bg-violet-800 motion-reduce:animate-none dark:bg-violet-200"
                    />
                    <span className="relative">{toast.message}</span>
                </p>
            )}
        </div>
    );
}
