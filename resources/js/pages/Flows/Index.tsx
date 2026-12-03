import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import Layout from '../../components/Layout';
import type { FlowSummary, TemplateSummary } from '../../types/flow';

interface Props {
    flows: FlowSummary[];
    templates: TemplateSummary[];
}

export default function Index({ flows, templates }: Props) {
    const { data, setData, post, processing, errors, reset } = useForm({
        name: '',
    });

    function createFlow(e: FormEvent) {
        e.preventDefault();
        post('/flows', {
            onSuccess: () => reset(),
        });
    }

    return (
        <Layout>
            <Head title="Flows" />

            <div className="mb-8 flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight text-white">Flows</h1>
                    <p className="mt-1 text-sm text-slate-400">
                        Build durable workflows with HTTP steps, delays, conditions, and human approvals.
                    </p>
                </div>

                <form onSubmit={createFlow} className="flex items-center gap-2">
                    <input
                        type="text"
                        placeholder="New flow name..."
                        value={data.name}
                        onChange={(e) => setData('name', e.target.value)}
                        required
                        className="rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white placeholder-slate-500 focus:border-indigo-500 focus:outline-none"
                    />
                    <button
                        type="submit"
                        disabled={processing}
                        className="rounded-lg bg-indigo-500 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-400 disabled:opacity-50"
                    >
                        New flow
                    </button>
                </form>
            </div>
            {errors.name && <p className="mb-4 text-xs text-rose-400">{errors.name}</p>}

            <section className="mb-10">
                <h2 className="mb-3 text-xs font-semibold uppercase tracking-wider text-slate-400">
                    Your flows
                </h2>
                {flows.length === 0 ? (
                    <div className="rounded-xl border border-dashed border-slate-800 bg-slate-900/40 p-8 text-center text-sm text-slate-400">
                        No flows yet. Create one above or start from a template below.
                    </div>
                ) : (
                    <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                        {flows.map((flow) => (
                            <Link
                                key={flow.id}
                                href={`/flows/${flow.id}`}
                                className="group rounded-xl border border-slate-800 bg-slate-900 p-5 transition hover:border-indigo-500/60 hover:bg-slate-900/90"
                            >
                                <div className="flex items-start justify-between gap-2">
                                    <h3 className="font-medium text-white group-hover:text-indigo-300">
                                        {flow.name}
                                    </h3>
                                    <span
                                        className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                            flow.published_version_id
                                                ? 'bg-emerald-500/15 text-emerald-400'
                                                : 'bg-slate-800 text-slate-400'
                                        }`}
                                    >
                                        {flow.published_version_id ? 'Published' : 'Draft'}
                                    </span>
                                </div>
                                <p className="mt-1 font-mono text-xs text-slate-500">{flow.slug}</p>
                                {flow.description && (
                                    <p className="mt-2 line-clamp-2 text-xs text-slate-400">
                                        {flow.description}
                                    </p>
                                )}
                            </Link>
                        ))}
                    </div>
                )}
            </section>

            <section>
                <h2 className="mb-3 text-xs font-semibold uppercase tracking-wider text-slate-400">
                    Start from a template
                </h2>
                <div className="grid gap-3 sm:grid-cols-3">
                    {templates.map((tpl) => (
                        <div
                            key={tpl.slug}
                            className="flex flex-col justify-between rounded-xl border border-slate-800 bg-slate-900/60 p-5"
                        >
                            <div>
                                <h3 className="font-medium text-white">{tpl.name}</h3>
                                <p className="mt-1.5 text-xs text-slate-400">{tpl.description}</p>
                            </div>
                            <button
                                type="button"
                                onClick={() => router.post(`/flows/from-template/${tpl.slug}`)}
                                className="mt-4 w-full rounded-lg border border-slate-700 bg-slate-800/70 px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-indigo-500 hover:text-white"
                            >
                                Use template
                            </button>
                        </div>
                    ))}
                </div>
            </section>
        </Layout>
    );
}
