import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import Toast from './components/Toast';
import { refreshWhenStale } from './staleRefresh';

void createInertiaApp({
    serverHead: true,
    withApp: (app) => (
        <>
            {app}
            <Toast />
        </>
    ),
    progress: {
        color: '#F53003',
    },
});

if (typeof document !== 'undefined') {
    refreshWhenStale();
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
