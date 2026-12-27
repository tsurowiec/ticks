import { router } from '@inertiajs/react';

const STALE_MS = 5 * 60 * 1000;

/** Reload the page's data when the user comes back to the app and it is older than five minutes. */
export function refreshWhenStale() {
    let refreshedAt = Date.now();
    let isRefreshing = false;

    function refresh() {
        if (isRefreshing) {
            return;
        }

        isRefreshing = true;
        router.reload({ preserveErrors: true, onFinish: () => (isRefreshing = false) });
    }

    function refreshIfStale() {
        if (document.visibilityState === 'visible' && Date.now() - refreshedAt > STALE_MS) {
            refresh();
        }
    }

    router.on('success', () => {
        refreshedAt = Date.now();
    });

    // A window left visible behind others gets only the focus event...
    document.addEventListener('visibilitychange', refreshIfStale);
    window.addEventListener('focus', refreshIfStale);

    // A browser that restores a closed page shows the data saved with it, however old...
    const [navigation] = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];

    if (navigation?.type === 'back_forward') {
        const stopListening = router.on('navigate', () => {
            stopListening();
            refresh();
        });
    }
}
