import { Head } from '@inertiajs/react';

interface Props {
    node: string;
    decision: string;
    recorded: string;
}

export default function Decided({ node, decision, recorded }: Props) {
    const isResumed =
        recorded === 'Delivered' || recorded === 'Queued' || recorded === 'Resumed';
    const isApproved = decision === 'approved';

    return (
        <div className="flex min-h-screen items-center justify-center bg-slate-950 px-4 text-slate-100">
            <Head title="Approval Decision" />
            <div className="w-full max-w-md rounded-xl border border-slate-800 bg-slate-900 p-8 text-center shadow-xl">
                <div
                    className={`mx-auto mb-4 inline-flex h-12 w-12 items-center justify-center rounded-full text-lg font-bold ${
                        isResumed
                            ? isApproved
                                ? 'bg-emerald-500/20 text-emerald-400'
                                : 'bg-rose-500/20 text-rose-400'
                            : 'bg-amber-500/20 text-amber-400'
                    }`}
                >
                    {isResumed ? (isApproved ? '✓' : '✕') : '!'}
                </div>

                <h1 className="text-xl font-semibold text-white">
                    {isResumed
                        ? `Step "${node}" ${decision}`
                        : recorded === 'AlreadyResumed' || recorded === 'AlreadyDecided'
                          ? 'Already decided'
                          : 'Approval link expired or not found'}
                </h1>

                <p className="mt-2 text-sm text-slate-400">
                    {isResumed
                        ? 'Your decision has been recorded and the workflow has resumed.'
                        : 'This approval link is single-use and is no longer waiting for a decision.'}
                </p>

                <div className="mt-6 rounded-lg border border-slate-800 bg-slate-950 px-4 py-3 text-xs text-slate-400">
                    Status: <span className="font-mono text-slate-200">{recorded}</span>
                </div>
            </div>
        </div>
    );
}
