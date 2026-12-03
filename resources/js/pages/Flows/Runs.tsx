import { Head, Link } from '@inertiajs/react';

import Layout from '../../components/Layout';
import type { FlowRunSummary } from '../../types/flow';

interface Props {
    flow: { id: number; name: string };
    runs: FlowRunSummary[];
}

const STATUS_STYLES: Record<string, string> = {
    completed: 'bg-emerald-500/15 text-emerald-400',
    running: 'bg-indigo-500/15 text-indigo-400',
    sleeping: 'bg-amber-500/15 text-amber-400',
    waiting: 'bg-sky-500/15 text-sky-400',
    failed: 'bg-rose-500/15 text-rose-400',
    cancelled: 'bg-slate-700 text-slate-300',
};

export default function Runs({ flow, runs }: Props) {
    return (
        <Layout>
            <Head title={`Runs · ${flow.name}`} />

            <div className="mb-6 flex items-center justify-between">
                <div>
                    <Link
                        href={`/flows/${flow.id}`}
                        className="text-xs text-slate-400 hover:text-white"
                    >
                        ← Back to {flow.name}
                    </Link>
                    <h1 className="mt-1 text-2xl font-semibold text-white">Runs</h1>
                </div>
            </div>

            <div className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-800 bg-slate-950/50 text-xs uppercase text-slate-400">
                        <tr>
                            <th className="px-4 py-3">Run</th>
                            <th className="px-4 py-3">Status</th>
                            <th className="px-4 py-3">Source</th>
                            <th className="px-4 py-3">Started</th>
                            <th className="px-4 py-3 text-right">Inspect</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-800">
                        {runs.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-8 text-center text-slate-400">
                                    No runs yet.
                                </td>
                            </tr>
                        ) : (
                            runs.map((run) => {
                                const status = run.status ?? 'pending';
                                return (
                                    <tr key={run.id} className="hover:bg-slate-800/40">
                                        <td className="px-4 py-3 font-mono text-xs text-white">
                                            #{run.id}
                                        </td>
                                        <td className="px-4 py-3">
                                            <span
                                                className={`rounded-full px-2.5 py-0.5 text-xs font-medium ${
                                                    STATUS_STYLES[status] ??
                                                    'bg-slate-800 text-slate-300'
                                                }`}
                                            >
                                                {status}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3 text-xs text-slate-300">
                                            {run.source}
                                        </td>
                                        <td className="px-4 py-3 text-xs text-slate-400">
                                            {run.created_at}
                                        </td>
                                        <td className="px-4 py-3 text-right">
                                            <Link
                                                href={`/runs/${run.id}`}
                                                className="text-xs font-medium text-indigo-400 hover:text-indigo-300"
                                            >
                                                View →
                                            </Link>
                                        </td>
                                    </tr>
                                );
                            })
                        )}
                    </tbody>
                </table>
            </div>
        </Layout>
    );
}
