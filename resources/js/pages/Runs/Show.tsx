import { Head, Link, router } from '@inertiajs/react';
import { useEffect } from 'react';

import Layout from '../../components/Layout';

interface WorkflowStep {
    name: string;
    status?: string;
    tries?: number;
    output?: unknown;
    error?: string | null;
}

interface WorkflowRunInfo {
    id?: string;
    status?: string;
    output?: unknown;
    error?: string | null;
    attributes?: Record<string, string>;
    steps?: WorkflowStep[];
}

interface Props {
    flow: { id: number; name: string };
    flow_run: { id: number; source: string; created_at: string };
    run: WorkflowRunInfo | null;
    trigger: Record<string, unknown> | null;
}

export default function Show({ flow, flow_run, run, trigger }: Props) {
    const status = (run?.status ?? 'pending').toLowerCase();
    const isActive =
        status === 'pending' ||
        status === 'running' ||
        status === 'sleeping' ||
        status === 'waiting';

    useEffect(() => {
        if (!isActive) return;
        const timer = setInterval(() => {
            router.reload({ only: ['run'] });
        }, 2000);
        return () => clearInterval(timer);
    }, [isActive]);

    const attributes = run?.attributes ?? {};
    const steps = run?.steps ?? [];

    return (
        <Layout>
            <Head title={`Run #${flow_run.id} · ${flow.name}`} />

            <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                <div>
                    <Link
                        href={`/flows/${flow.id}/runs`}
                        className="text-xs text-slate-400 hover:text-white"
                    >
                        ← All runs for {flow.name}
                    </Link>
                    <div className="mt-1 flex items-center gap-3">
                        <h1 className="text-2xl font-semibold text-white">Run #{flow_run.id}</h1>
                        <span className="rounded-full bg-slate-800 px-2.5 py-0.5 text-xs font-medium text-slate-200">
                            {status}
                        </span>
                        <span className="text-xs text-slate-400">via {flow_run.source}</span>
                    </div>
                </div>

                {isActive && (
                    <button
                        type="button"
                        onClick={() => router.post(`/runs/${flow_run.id}/cancel`)}
                        className="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3.5 py-1.5 text-xs font-medium text-rose-300 transition hover:bg-rose-500/20"
                    >
                        Cancel run
                    </button>
                )}
            </div>

            {Object.keys(attributes).length > 0 && (
                <div className="mb-6 rounded-xl border border-sky-500/30 bg-sky-950/20 p-4">
                    <h2 className="mb-2 text-xs font-semibold uppercase tracking-wider text-sky-300">
                        Active wait links
                    </h2>
                    <div className="space-y-2 text-xs">
                        {Object.entries(attributes).map(([key, val]) => (
                            <div key={key} className="flex flex-wrap items-center gap-2">
                                <span className="font-mono text-slate-400">{key}:</span>
                                <a
                                    href={val}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="break-all font-mono text-sky-300 underline hover:text-sky-200"
                                >
                                    {val}
                                </a>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            <div className="grid gap-6 lg:grid-cols-3">
                <div className="space-y-3 lg:col-span-2">
                    <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                        Step timeline
                    </h2>
                    {steps.length === 0 ? (
                        <div className="rounded-xl border border-slate-800 bg-slate-900 p-6 text-sm text-slate-400">
                            Waiting for worker to execute steps...
                        </div>
                    ) : (
                        steps.map((step, idx) => (
                            <div
                                key={`${step.name}-${idx}`}
                                className="rounded-xl border border-slate-800 bg-slate-900 p-4"
                            >
                                <div className="flex items-center justify-between">
                                    <span className="font-mono text-sm font-medium text-white">
                                        {step.name}
                                    </span>
                                    <span className="text-xs text-slate-400">
                                        {step.status ?? 'recorded'}
                                        {step.tries ? ` · ${step.tries} tries` : ''}
                                    </span>
                                </div>
                                {step.error && (
                                    <pre className="mt-2 overflow-x-auto rounded bg-rose-950/40 p-2 text-xs text-rose-300">
                                        {step.error}
                                    </pre>
                                )}
                                {step.output !== undefined && step.output !== null && (
                                    <pre className="mt-2 overflow-x-auto rounded bg-slate-950 p-2 text-xs text-slate-300">
                                        {JSON.stringify(step.output, null, 2)}
                                    </pre>
                                )}
                            </div>
                        ))
                    )}
                </div>

                <div className="space-y-4">
                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                        <h2 className="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-400">
                            Trigger payload
                        </h2>
                        <pre className="overflow-x-auto rounded bg-slate-950 p-3 text-xs text-slate-300">
                            {JSON.stringify(trigger ?? {}, null, 2)}
                        </pre>
                    </div>

                    {run?.output !== undefined && run?.output !== null && (
                        <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                            <h2 className="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-400">
                                Outcome
                            </h2>
                            <pre className="overflow-x-auto rounded bg-slate-950 p-3 text-xs text-emerald-300">
                                {JSON.stringify(run.output, null, 2)}
                            </pre>
                        </div>
                    )}
                </div>
            </div>
        </Layout>
    );
}
