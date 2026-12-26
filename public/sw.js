self.addEventListener('push', (event) => {
    const { title, body, tag } = event.data.json();

    event.waitUntil(
        self.registration.showNotification(title, { body, tag, renotify: true, icon: '/apple-touch-icon.png' }),
    );
});

self.addEventListener('notificationclick', (event) => {
    event.notification.close();

    event.waitUntil(
        (async () => {
            const [open] = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });

            return open ? open.focus() : self.clients.openWindow('/');
        })(),
    );
});
