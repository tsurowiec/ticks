import { Form, Head } from '@inertiajs/react';

import Field from '../../components/Field';

export default function Login() {
    return (
        <>
            <Head title="Log in" />

            <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="w-full max-w-sm rounded-lg bg-white p-8 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                    <h1 className="mb-6 text-lg font-medium">Log in</h1>

                    <Form
                        action="/login"
                        method="post"
                        resetOnError={['password']}
                        transform={(data) => ({ ...data, remember: data.remember === 'on' })}
                        className="flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field name="email" label="Email address" error={errors.email}>
                                    {(control) => (
                                        <input {...control} type="email" autoComplete="username" required autoFocus />
                                    )}
                                </Field>

                                <Field name="password" label="Password" error={errors.password}>
                                    {(control) => (
                                        <input {...control} type="password" autoComplete="current-password" required />
                                    )}
                                </Field>

                                <label className="flex items-center gap-2 text-sm">
                                    <input type="checkbox" name="remember" />
                                    Remember me
                                </label>

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-sm bg-[#1b1b18] px-5 py-2 text-sm font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                                >
                                    {processing ? 'Logging in...' : 'Log in'}
                                </button>
                            </>
                        )}
                    </Form>
                </main>
            </div>
        </>
    );
}
