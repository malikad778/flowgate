import { Link, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface LayoutProps {
    title?: string;
    children: ReactNode;
}

export default function Layout({ children }: LayoutProps) {
    return (
        <div className="min-h-screen bg-slate-950 text-slate-100">
            <header className="border-b border-slate-800 bg-slate-900/80 backdrop-blur">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-3.5">
                    <div className="flex items-center gap-6">
                        <Link
                            href="/flows"
                            className="flex items-center gap-2 text-base font-semibold tracking-tight text-white"
                        >
                            <span className="inline-flex h-7 w-7 items-center justify-center rounded-lg bg-indigo-500 text-xs font-bold text-white">
                                FG
                            </span>
                            Flowgate
                        </Link>
                        <nav className="flex items-center gap-4 text-sm text-slate-300">
                            <Link href="/flows" className="transition hover:text-white">
                                Flows
                            </Link>
                        </nav>
                    </div>
                    <button
                        type="button"
                        onClick={() => router.post('/logout')}
                        className="rounded-md border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-500 hover:text-white"
                    >
                        Log out
                    </button>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-6 py-8">{children}</main>
        </div>
    );
}
