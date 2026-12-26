import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface SharedProps {
    [key: string]: unknown;
    name: string;
    auth: {
        user: { name: string; email: string; avatarUrl: string };
    };
}

const menuItemClasses =
    'flex min-h-11 w-full cursor-pointer items-center px-4 text-left text-sm hover:bg-[#1b1b18]/5 dark:hover:bg-white/5';

export default function AppLayout({ children }: { children?: ReactNode }) {
    const { name, auth } = usePage<SharedProps>().props;

    return (
        <div className="min-h-dvh bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="sticky top-0 z-10 mx-auto max-w-[574px] border-b border-violet-400 min-[574px]:rounded-b-lg bg-violet-300 dark:border-[#3E3E3A] dark:bg-[#161615]">
                <div className="flex h-14 items-center justify-between gap-4 px-4">
                    <Link href="/" className="flex min-h-11 min-w-0 items-center gap-2">
                        <Logo />
                        <span className="truncate font-semibold">{name}</span>
                    </Link>

                    <div className="flex shrink-0 items-center gap-2">
                        <Link
                            href="/task-drafts/create"
                            aria-label="Magic add"
                            className="flex size-11 cursor-pointer items-center justify-center rounded-full bg-white/50 hover:bg-white/80 dark:bg-white/10 dark:hover:bg-white/20"
                        >
                            <SparklesIcon />
                        </Link>

                        <Link
                            href="/tasks/create"
                            aria-label="Add task"
                            className="flex size-11 cursor-pointer items-center justify-center rounded-full bg-white/50 hover:bg-white/80 dark:bg-white/10 dark:hover:bg-white/20"
                        >
                            <PlusIcon />
                        </Link>

                        <UserMenu user={auth.user} />
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-[574px] p-4">{children}</main>
        </div>
    );
}

function UserMenu({ user }: { user: SharedProps['auth']['user'] }) {
    return (
        <>
            <button
                type="button"
                popoverTarget="user-menu"
                aria-label="Account menu"
                className="flex size-11 cursor-pointer items-center justify-center rounded-full"
            >
                <span className="relative flex size-11 items-center justify-center overflow-hidden rounded-full bg-[#1b1b18]/10 font-medium dark:bg-white/15">
                    {initials(user.name)}
                    <img
                        src={user.avatarUrl}
                        alt=""
                        referrerPolicy="no-referrer"
                        className="absolute inset-0 size-full object-cover"
                    />
                </span>
            </button>

            <div
                id="user-menu"
                popover="auto"
                className="fixed inset-auto top-15 right-[max(1rem,calc(50%-271px))] m-0 w-60 rounded-lg border border-[#e3e3e0] bg-white py-1 text-[#1b1b18] shadow-lg dark:border-[#3E3E3A] dark:bg-[#161615] dark:text-[#EDEDEC]"
            >
                <div className="border-b border-[#e3e3e0] px-4 py-3 text-sm dark:border-[#3E3E3A]">
                    <p className="truncate font-medium">{user.name}</p>
                    <p className="truncate text-[#706f6c] dark:text-[#A1A09A]">{user.email}</p>
                </div>

                <button
                    type="button"
                    popoverTarget="user-menu"
                    popoverTargetAction="hide"
                    className={`mt-1 ${menuItemClasses}`}
                >
                    Profile &amp; settings
                </button>
                <Link href="/logout" method="post" as="button" className={menuItemClasses}>
                    Log out
                </Link>
            </div>
        </>
    );
}

function initials(name: string) {
    const words = name.trim().split(/\s+/);
    const letters = words.length > 1 ? [words[0], words[words.length - 1]] : words;

    return letters.map((word) => Array.from(word)[0]?.toUpperCase() ?? '').join('');
}

function Logo() {
    return (
        <svg viewBox="0 0 32 32" aria-hidden="true" className="size-11 shrink-0">
            <circle cx="16" cy="16" r="16" className="fill-violet-800" />
            <path
                d="m9 16.5 5 5 9-11"
                fill="none"
                stroke="#fff"
                strokeWidth="3"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function SparklesIcon() {
    return (
        <svg
            viewBox="0 0 24 24"
            aria-hidden="true"
            className="size-6"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinejoin="round"
            strokeLinecap="round"
        >
            <path d="M10 5l1.9 5.1L17 12l-5.1 1.9L10 19l-1.9-5.1L3 12l5.1-1.9zM19 3v4M17 5h4M19 17v4M17 19h4" />
        </svg>
    );
}

function PlusIcon() {
    return (
        <svg
            viewBox="0 0 24 24"
            aria-hidden="true"
            className="size-6"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
        >
            <path d="M12 5v14M5 12h14" />
        </svg>
    );
}
