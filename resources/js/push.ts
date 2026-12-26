import { http } from '@inertiajs/react';

export type PushStatus = 'loading' | 'unsupported' | 'blocked' | 'off' | 'on';

const isSupported = () => 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window;

export async function pushStatus(): Promise<PushStatus> {
    if (!isSupported()) {
        return 'unsupported';
    }

    if (Notification.permission === 'denied') {
        return 'blocked';
    }

    return (await currentSubscription()) ? 'on' : 'off';
}

/** Must run from a click, because browsers only ask for permission then. */
export async function enablePush(vapidPublicKey: string): Promise<PushStatus> {
    const permission = await Notification.requestPermission();

    if (permission !== 'granted') {
        return permission === 'denied' ? 'blocked' : 'off';
    }

    await navigator.serviceWorker.register('/sw.js');
    const registration = await navigator.serviceWorker.ready;

    // A subscription made with an older key would make subscribing fail...
    await unsubscribeBrowser();

    const subscription = await registration.pushManager.subscribe({
        userVisibleOnly: true,
        applicationServerKey: vapidPublicKey,
    });

    try {
        await save(subscription);
    } catch (error) {
        await subscription.unsubscribe();
        throw error;
    }

    return 'on';
}

export async function disablePush(): Promise<PushStatus> {
    const subscription = await currentSubscription();

    if (subscription) {
        await request('delete', { endpoint: subscription.endpoint });
        await subscription.unsubscribe();
    }

    return 'off';
}

/** Stops notifications without telling the server, which finds out the next time it sends one. */
export async function unsubscribeBrowser() {
    await (await currentSubscription())?.unsubscribe();
}

let syncedUser: string | null = null;

/** Once per visit, tell the server about this browser's timezone and who uses it now. */
export async function syncPush(user: string) {
    if (syncedUser === user || !isSupported()) {
        return;
    }

    syncedUser = user;

    const subscription = await currentSubscription();

    if (subscription) {
        await save(subscription);
    }
}

async function currentSubscription() {
    if (!isSupported()) {
        return null;
    }

    const registration = await navigator.serviceWorker.getRegistration('/');

    return (await registration?.pushManager.getSubscription()) ?? null;
}

async function save(subscription: PushSubscription) {
    const { endpoint, keys } = subscription.toJSON();

    await request('post', {
        endpoint,
        p256dh: keys?.p256dh,
        auth: keys?.auth,
        timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    });
}

function request(method: 'post' | 'delete', data: Record<string, unknown>) {
    return http
        .getClient()
        .request({ method, url: '/push-subscriptions', data, headers: { Accept: 'application/json' } });
}
