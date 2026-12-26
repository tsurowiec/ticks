import { Form } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import { currentAppearance, currentTiles, setAppearance, setTiles, type Appearance, type Tiles } from '../appearance';
import Field from '../components/Field';
import SegmentedControl from '../components/SegmentedControl';
import AppLayout from '../layouts/AppLayout';
import { disablePush, enablePush, pushStatus, sendTestReminder, type PushStatus } from '../push';

const appearances: { value: Appearance; label: string }[] = [
    { value: 'system', label: 'System' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
];

const tileSizes: { value: Tiles; label: string }[] = [
    { value: 'regular', label: 'Regular' },
    { value: 'compact', label: 'Compact' },
];

const buttonClasses =
    'min-h-11 cursor-pointer rounded-sm bg-[#1b1b18] px-5 py-2 text-sm font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white';

const secondaryButtonClasses =
    'min-h-11 cursor-pointer rounded-sm border border-[#e3e3e0] px-5 py-2 text-sm font-medium hover:border-[#1915014a] disabled:opacity-50 dark:border-[#3E3E3A] dark:hover:border-[#62605b]';

const hintClasses = 'text-sm text-[#706f6c] dark:text-[#A1A09A]';

export default function Settings({ vapidPublicKey }: { vapidPublicKey: string | null }) {
    return (
        <AppLayout>
            <h1 className="mb-6 text-lg font-medium">Settings</h1>

            <div className="flex flex-col gap-3">
                <Section title="Appearance">
                    <AppearancePicker />
                </Section>
                <Section title="Change password">
                    <PasswordForm />
                </Section>
                <Section title="Notifications">
                    <NotificationSwitch vapidPublicKey={vapidPublicKey} />
                </Section>
            </div>
        </AppLayout>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <details
            name="settings"
            className="group rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]"
        >
            <summary className="flex min-h-13 cursor-pointer list-none items-center justify-between gap-4 rounded-lg px-4 font-medium [&::-webkit-details-marker]:hidden">
                {title}
                <svg
                    viewBox="0 0 24 24"
                    aria-hidden="true"
                    className="size-4 shrink-0 transition-transform group-open:rotate-180 motion-reduce:transition-none"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                >
                    <path d="m6 9 6 6 6-6" />
                </svg>
            </summary>
            <div className="px-4 pt-1 pb-4">{children}</div>
        </details>
    );
}

function PasswordForm() {
    return (
        <Form
            action="/password"
            method="put"
            resetOnSuccess
            resetOnError
            options={{ preserveScroll: true }}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <Field name="current_password" label="Current password" error={errors.current_password}>
                        {(control) => <input {...control} type="password" autoComplete="current-password" required />}
                    </Field>

                    <Field name="password" label="New password (at least 8 characters)" error={errors.password}>
                        {(control) => (
                            <input {...control} type="password" autoComplete="new-password" minLength={8} required />
                        )}
                    </Field>

                    <Field name="password_confirmation" label="Repeat new password">
                        {(control) => <input {...control} type="password" autoComplete="new-password" required />}
                    </Field>

                    <p className={hintClasses}>This logs you out on your other devices.</p>

                    <button type="submit" disabled={processing} className={buttonClasses}>
                        {processing ? 'Saving...' : 'Change password'}
                    </button>
                </>
            )}
        </Form>
    );
}

function AppearancePicker() {
    const [appearance, setSelectedAppearance] = useState(currentAppearance);
    const [tiles, setSelectedTiles] = useState(currentTiles);

    return (
        <div className="flex flex-col gap-4">
            <div className="flex flex-col gap-1.5">
                <p aria-hidden="true" className="text-sm font-medium">
                    Theme
                </p>
                <SegmentedControl
                    name="appearance"
                    legend="Theme"
                    options={appearances}
                    value={appearance}
                    onChange={(value) => {
                        setSelectedAppearance(value);
                        setAppearance(value);
                    }}
                />
            </div>

            <div className="flex flex-col gap-1.5">
                <p aria-hidden="true" className="text-sm font-medium">
                    Tiles
                </p>
                <SegmentedControl
                    name="tiles"
                    legend="Tiles"
                    options={tileSizes}
                    value={tiles}
                    onChange={(value) => {
                        setSelectedTiles(value);
                        setTiles(value);
                    }}
                />
            </div>
        </div>
    );
}

function NotificationSwitch({ vapidPublicKey }: { vapidPublicKey: string | null }) {
    const [status, setStatus] = useState<PushStatus>('loading');
    const [isSaving, setIsSaving] = useState(false);
    const [hasFailed, setHasFailed] = useState(false);
    const [testArrival, setTestArrival] = useState<string | null>(null);

    useEffect(() => {
        pushStatus()
            .then(setStatus)
            .catch(() => setStatus('unsupported'));
    }, []);

    if (!vapidPublicKey) {
        return <p className={hintClasses}>Notifications aren't set up on the server.</p>;
    }

    if (status === 'unsupported') {
        return (
            <p className={hintClasses}>
                This browser doesn't support notifications here. On an iPhone or iPad, add Ticks to the Home Screen and
                open it from there.
            </p>
        );
    }

    if (status === 'blocked') {
        return (
            <p className={hintClasses}>
                Notifications are blocked. Allow them for this site in your browser's settings, then reload the page.
            </p>
        );
    }

    async function run(action: () => Promise<void>) {
        setIsSaving(true);
        setHasFailed(false);
        setTestArrival(null);

        try {
            await action();
        } catch (error) {
            console.error(error);
            setHasFailed(true);
        } finally {
            setIsSaving(false);
        }
    }

    const toggle = (publicKey: string) =>
        run(async () => setStatus(await (status === 'on' ? disablePush() : enablePush(publicKey))));

    const sendTest = () =>
        run(async () => {
            await sendTestReminder();
            const arrival = new Date(Date.now() + 2 * 60 * 1000);
            setTestArrival(arrival.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }));
        });

    return (
        <div className="flex flex-col gap-4">
            <p className={hintClasses}>
                Open tasks are announced the day before at 20:00, and on the day at 08:00 and 20:00. Countdowns are
                announced a week before and the day before at 20:00, and on the day at 08:00.
            </p>

            <button
                type="button"
                disabled={status === 'loading' || isSaving}
                onClick={() => void toggle(vapidPublicKey)}
                className={buttonClasses}
            >
                {status === 'on' ? 'Turn off on this device' : 'Turn on on this device'}
            </button>

            {status === 'on' && (
                <button
                    type="button"
                    disabled={isSaving}
                    onClick={() => void sendTest()}
                    className={secondaryButtonClasses}
                >
                    Send a test in 2 minutes
                </button>
            )}

            <p role="status" className={`${hintClasses} empty:hidden`}>
                {testArrival && `A test notification will arrive around ${testArrival}. You can close Ticks now.`}
            </p>

            {hasFailed && (
                <p role="alert" className="text-sm text-red-600 dark:text-red-400">
                    That didn't work. Please try again.
                </p>
            )}
        </div>
    );
}
