import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import Layout from '../../components/Layout';
import type {
    ConditionOp,
    DelayUnit,
    FlowDetail,
    FlowGraph,
    FlowNode,
    FlowRunSummary,
    HttpMethod,
} from '../../types/flow';

interface Props {
    flow: FlowDetail;
    webhook_url: string;
    webhook_secret: string;
    last_runs: FlowRunSummary[];
}

const STEP_LABELS: Record<FlowNode['type'], string> = {
    http_request: 'HTTP Request',
    delay: 'Delay',
    condition: 'Condition',
    approval: 'Approval',
    wait_webhook: 'Wait for Webhook',
};

function makeDefaultNode(type: FlowNode['type'], index: number): FlowNode {
    const id = `step_${index + 1}`;
    switch (type) {
        case 'http_request':
            return { id, type, method: 'POST', url: 'https://example.com/webhook', body: '{}' };
        case 'delay':
            return { id, type, amount: 5, unit: 'minutes' };
        case 'condition':
            return { id, type, left: '{{trigger.amount}}', op: 'gt', right: '100' };
        case 'approval':
            return { id, type, message: 'Please approve this request', timeout_hours: 72 };
        case 'wait_webhook':
            return { id, type, timeout_hours: 48 };
    }
}

export default function Show({ flow, webhook_url, webhook_secret, last_runs }: Props) {
    const [graph, setGraph] = useState<FlowGraph>(
        flow.draft_graph ?? { version: 1, nodes: [] },
    );
    const [selectedIndex, setSelectedIndex] = useState<number | null>(
        flow.draft_graph?.nodes?.length ? 0 : null,
    );
    const [saving, setSaving] = useState(false);
    const [publishing, setPublishing] = useState(false);
    const [runPayload, setRunPayload] = useState('{\n  "amount": 1500\n}');
    const [errorMsg, setErrorMsg] = useState<string | null>(null);

    const selectedNode =
        selectedIndex !== null && graph.nodes[selectedIndex] ? graph.nodes[selectedIndex] : null;

    function addStep(type: FlowNode['type']) {
        const next = [...graph.nodes, makeDefaultNode(type, graph.nodes.length)];
        setGraph({ ...graph, nodes: next });
        setSelectedIndex(next.length - 1);
    }

    function updateNode(index: number, updated: FlowNode) {
        const next = graph.nodes.map((n, i) => (i === index ? updated : n));
        setGraph({ ...graph, nodes: next });
    }

    function moveNode(index: number, dir: -1 | 1) {
        const target = index + dir;
        if (target < 0 || target >= graph.nodes.length) return;
        const next = [...graph.nodes];
        [next[index], next[target]] = [next[target], next[index]];
        setGraph({ ...graph, nodes: next });
        setSelectedIndex(target);
    }

    function removeNode(index: number) {
        const next = graph.nodes.filter((_, i) => i !== index);
        setGraph({ ...graph, nodes: next });
        setSelectedIndex(next.length > 0 ? Math.min(index, next.length - 1) : null);
    }

    function saveDraft() {
        setSaving(true);
        setErrorMsg(null);
        router.put(
            `/flows/${flow.id}/draft`,
            { graph: graph as unknown as Record<string, unknown> } as never,
            {
                preserveScroll: true,
                onFinish: () => setSaving(false),
                onError: (errs) => setErrorMsg(Object.values(errs).join(', ') || 'Invalid graph'),
            },
        );
    }

    function publishFlow() {
        setPublishing(true);
        setErrorMsg(null);
        router.post(
            `/flows/${flow.id}/publish`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setPublishing(false),
                onError: (errs) => setErrorMsg(Object.values(errs).join(', ') || 'Publish failed'),
            },
        );
    }

    function runNow() {
        setErrorMsg(null);
        let parsed: Record<string, unknown> = {};
        try {
            parsed = JSON.parse(runPayload);
        } catch {
            setErrorMsg('Run payload must be valid JSON');
            return;
        }
        router.post(`/flows/${flow.id}/runs`, { payload: parsed } as never, {
            onError: (errs) => setErrorMsg(Object.values(errs).join(', ') || 'Could not start run'),
        });
    }

    return (
        <Layout>
            <Head title={flow.name} />

            <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                <div>
                    <Link href="/flows" className="text-xs text-slate-400 hover:text-white">
                        ← All flows
                    </Link>
                    <div className="mt-1 flex items-center gap-3">
                        <h1 className="text-2xl font-semibold text-white">{flow.name}</h1>
                        <span
                            className={`rounded-full px-2.5 py-0.5 text-xs font-medium ${
                                flow.published_version_id
                                    ? 'bg-emerald-500/15 text-emerald-400'
                                    : 'bg-slate-800 text-slate-400'
                            }`}
                        >
                            {flow.published_version_id ? 'Published' : 'Draft only'}
                        </span>
                    </div>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    <Link
                        href={`/flows/${flow.id}/runs`}
                        className="rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-300 hover:border-slate-500 hover:text-white"
                    >
                        Runs
                    </Link>
                    <button
                        type="button"
                        onClick={saveDraft}
                        disabled={saving}
                        className="rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-1.5 text-xs font-medium text-white transition hover:border-slate-500 disabled:opacity-50"
                    >
                        {saving ? 'Saving...' : 'Save draft'}
                    </button>
                    <button
                        type="button"
                        onClick={publishFlow}
                        disabled={publishing}
                        className="rounded-lg bg-indigo-500 px-3.5 py-1.5 text-xs font-medium text-white transition hover:bg-indigo-400 disabled:opacity-50"
                    >
                        {publishing ? 'Publishing...' : 'Publish'}
                    </button>
                    <button
                        type="button"
                        onClick={() => {
                            if (confirm(`Delete "${flow.name}"?`)) {
                                router.delete(`/flows/${flow.id}`);
                            }
                        }}
                        className="rounded-lg border border-rose-500/30 px-3 py-1.5 text-xs font-medium text-rose-400 transition hover:bg-rose-950/50"
                    >
                        Delete
                    </button>
                </div>
            </div>

            {errorMsg && (
                <div className="mb-4 rounded-lg border border-rose-500/40 bg-rose-950/40 px-4 py-2.5 text-xs text-rose-300">
                    {errorMsg}
                </div>
            )}

            <div className="grid gap-6 lg:grid-cols-3">
                {/* Left: Linear step list */}
                <div className="space-y-3 lg:col-span-2">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                            Steps ({graph.nodes.length})
                        </h2>
                        <div className="flex flex-wrap gap-1.5">
                            {(Object.keys(STEP_LABELS) as FlowNode['type'][]).map((type) => (
                                <button
                                    key={type}
                                    type="button"
                                    onClick={() => addStep(type)}
                                    className="rounded-md border border-slate-700 bg-slate-900 px-2.5 py-1 text-xs text-slate-300 transition hover:border-indigo-500 hover:text-white"
                                >
                                    + {STEP_LABELS[type]}
                                </button>
                            ))}
                        </div>
                    </div>

                    {graph.nodes.length === 0 ? (
                        <div className="rounded-xl border border-dashed border-slate-800 bg-slate-900/40 p-10 text-center text-sm text-slate-400">
                            No steps yet. Add a step above to build your flow.
                        </div>
                    ) : (
                        <div className="space-y-2.5">
                            {graph.nodes.map((node, idx) => (
                                <div
                                    key={`${node.id}-${idx}`}
                                    onClick={() => setSelectedIndex(idx)}
                                    className={`cursor-pointer rounded-xl border p-4 transition ${
                                        selectedIndex === idx
                                            ? 'border-indigo-500 bg-slate-900'
                                            : 'border-slate-800 bg-slate-900/60 hover:border-slate-700'
                                    }`}
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <div className="flex items-center gap-2.5">
                                            <span className="inline-flex h-6 w-6 items-center justify-center rounded-full bg-slate-800 font-mono text-xs text-slate-300">
                                                {idx + 1}
                                            </span>
                                            <span className="font-mono text-sm font-medium text-white">
                                                {node.id}
                                            </span>
                                            <span className="rounded bg-indigo-500/15 px-2 py-0.5 text-[11px] font-medium text-indigo-300">
                                                {STEP_LABELS[node.type]}
                                            </span>
                                        </div>
                                        <div
                                            className="flex items-center gap-1"
                                            onClick={(e) => e.stopPropagation()}
                                        >
                                            <button
                                                type="button"
                                                onClick={() => moveNode(idx, -1)}
                                                disabled={idx === 0}
                                                className="rounded px-2 py-1 text-xs text-slate-400 hover:bg-slate-800 hover:text-white disabled:opacity-30"
                                            >
                                                ↑
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => moveNode(idx, 1)}
                                                disabled={idx === graph.nodes.length - 1}
                                                className="rounded px-2 py-1 text-xs text-slate-400 hover:bg-slate-800 hover:text-white disabled:opacity-30"
                                            >
                                                ↓
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => removeNode(idx)}
                                                className="rounded px-2 py-1 text-xs text-rose-400 hover:bg-rose-950/50"
                                            >
                                                ✕
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </div>

                {/* Right: Step inspector + Run now + Webhook */}
                <div className="space-y-5">
                    {selectedNode && selectedIndex !== null && (
                        <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                            <h2 className="mb-3 text-xs font-semibold uppercase tracking-wider text-slate-400">
                                Edit step: {STEP_LABELS[selectedNode.type]}
                            </h2>
                            <div className="space-y-3 text-xs">
                                <div>
                                    <label className="mb-1 block text-slate-400">Step ID</label>
                                    <input
                                        type="text"
                                        value={selectedNode.id}
                                        onChange={(e) =>
                                            updateNode(selectedIndex, {
                                                ...selectedNode,
                                                id: e.target.value,
                                            })
                                        }
                                        className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                    />
                                </div>

                                {selectedNode.type === 'http_request' && (
                                    <>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Method
                                            </label>
                                            <select
                                                value={selectedNode.method}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        method: e.target.value as HttpMethod,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            >
                                                {['GET', 'POST', 'PUT', 'PATCH', 'DELETE'].map(
                                                    (m) => (
                                                        <option key={m} value={m}>
                                                            {m}
                                                        </option>
                                                    ),
                                                )}
                                            </select>
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">URL</label>
                                            <input
                                                type="text"
                                                value={selectedNode.url}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        url: e.target.value,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Headers (JSON object, optional)
                                            </label>
                                            <textarea
                                                rows={2}
                                                placeholder='{"Authorization": "Bearer ..."}'
                                                value={
                                                    selectedNode.headers
                                                        ? JSON.stringify(selectedNode.headers)
                                                        : ''
                                                }
                                                onChange={(e) => {
                                                    const raw = e.target.value.trim();
                                                    if (!raw) {
                                                        updateNode(selectedIndex, {
                                                            ...selectedNode,
                                                            headers: undefined,
                                                        });
                                                        return;
                                                    }
                                                    try {
                                                        const parsed = JSON.parse(raw);
                                                        if (
                                                            parsed &&
                                                            typeof parsed === 'object' &&
                                                            !Array.isArray(parsed)
                                                        ) {
                                                            updateNode(selectedIndex, {
                                                                ...selectedNode,
                                                                headers: parsed,
                                                            });
                                                        }
                                                    } catch {
                                                        // allow typing until valid JSON
                                                    }
                                                }}
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Body (supports {'{{trigger.*}}'})
                                            </label>
                                            <textarea
                                                rows={3}
                                                value={selectedNode.body ?? ''}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        body: e.target.value,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                            />
                                        </div>
                                    </>
                                )}

                                {selectedNode.type === 'delay' && (
                                    <div className="grid grid-cols-2 gap-2">
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Amount
                                            </label>
                                            <input
                                                type="number"
                                                min={1}
                                                value={selectedNode.amount}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        amount: Number(e.target.value) || 1,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">Unit</label>
                                            <select
                                                value={selectedNode.unit}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        unit: e.target.value as DelayUnit,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            >
                                                {['seconds', 'minutes', 'hours', 'days'].map(
                                                    (u) => (
                                                        <option key={u} value={u}>
                                                            {u}
                                                        </option>
                                                    ),
                                                )}
                                            </select>
                                        </div>
                                    </div>
                                )}

                                {selectedNode.type === 'condition' && (
                                    <>
                                        <div>
                                            <label className="mb-1 block text-slate-400">Left</label>
                                            <input
                                                type="text"
                                                value={selectedNode.left}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        left: e.target.value,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Operator
                                            </label>
                                            <select
                                                value={selectedNode.op}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        op: e.target.value as ConditionOp,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            >
                                                {['eq', 'neq', 'gt', 'lt', 'contains', 'exists'].map(
                                                    (op) => (
                                                        <option key={op} value={op}>
                                                            {op}
                                                        </option>
                                                    ),
                                                )}
                                            </select>
                                        </div>
                                        {selectedNode.op !== 'exists' && (
                                            <div>
                                                <label className="mb-1 block text-slate-400">
                                                    Right
                                                </label>
                                                <input
                                                    type="text"
                                                    value={selectedNode.right ?? ''}
                                                    onChange={(e) =>
                                                        updateNode(selectedIndex, {
                                                            ...selectedNode,
                                                            right: e.target.value,
                                                        })
                                                    }
                                                    className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                                />
                                            </div>
                                        )}
                                    </>
                                )}

                                {selectedNode.type === 'approval' && (
                                    <>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Message
                                            </label>
                                            <textarea
                                                rows={2}
                                                value={selectedNode.message}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        message: e.target.value,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Notify webhook URL (optional)
                                            </label>
                                            <input
                                                type="text"
                                                value={selectedNode.notify ?? ''}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        notify: e.target.value || undefined,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-white"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-slate-400">
                                                Timeout (hours)
                                            </label>
                                            <input
                                                type="number"
                                                min={1}
                                                max={720}
                                                value={selectedNode.timeout_hours}
                                                onChange={(e) =>
                                                    updateNode(selectedIndex, {
                                                        ...selectedNode,
                                                        timeout_hours: Number(e.target.value) || 72,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                            />
                                        </div>
                                    </>
                                )}

                                {selectedNode.type === 'wait_webhook' && (
                                    <div>
                                        <label className="mb-1 block text-slate-400">
                                            Timeout (hours)
                                        </label>
                                        <input
                                            type="number"
                                            min={1}
                                            max={720}
                                            value={selectedNode.timeout_hours}
                                            onChange={(e) =>
                                                updateNode(selectedIndex, {
                                                    ...selectedNode,
                                                    timeout_hours: Number(e.target.value) || 48,
                                                })
                                            }
                                            className="w-full rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-white"
                                        />
                                    </div>
                                )}
                            </div>
                        </div>
                    )}

                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                        <h2 className="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-400">
                            Run manually
                        </h2>
                        <textarea
                            rows={3}
                            value={runPayload}
                            onChange={(e) => setRunPayload(e.target.value)}
                            className="w-full rounded border border-slate-700 bg-slate-950 p-2 font-mono text-xs text-white"
                        />
                        <button
                            type="button"
                            onClick={runNow}
                            disabled={!flow.published_version_id}
                            className="mt-2 w-full rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-medium text-white transition hover:bg-emerald-500 disabled:opacity-40"
                        >
                            {flow.published_version_id ? 'Run now' : 'Publish first to run'}
                        </button>
                    </div>

                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-4 text-xs">
                        <h2 className="mb-2 font-semibold uppercase tracking-wider text-slate-400">
                            Webhook trigger
                        </h2>
                        <p className="break-all font-mono text-slate-300">{webhook_url}</p>
                        <p className="mt-2 text-slate-400">
                            Secret:{' '}
                            <span className="break-all font-mono text-slate-300">
                                {webhook_secret}
                            </span>
                        </p>
                        <pre className="mt-3 overflow-x-auto rounded bg-slate-950 p-2.5 font-mono text-[11px] text-slate-300">
                            {`BODY='{"amount":1500}'
SIG="sha256=$(printf '%s' "$BODY" | openssl dgst -sha256 -hmac '${webhook_secret}' | awk '{print $2}')"
curl -X POST '${webhook_url}' \\
  -H 'Content-Type: application/json' \\
  -H "X-Flowgate-Signature: $SIG" \\
  -d "$BODY"`}
                        </pre>
                    </div>

                    {last_runs.length > 0 && (
                        <div className="rounded-xl border border-slate-800 bg-slate-900 p-4 text-xs">
                            <h2 className="mb-2 font-semibold uppercase tracking-wider text-slate-400">
                                Recent runs
                            </h2>
                            <div className="space-y-1.5">
                                {last_runs.map((r) => (
                                    <Link
                                        key={r.id}
                                        href={`/runs/${r.id}`}
                                        className="flex items-center justify-between rounded px-2 py-1 hover:bg-slate-800"
                                    >
                                        <span className="font-mono text-white">#{r.id}</span>
                                        <span className="text-slate-400">{r.source}</span>
                                    </Link>
                                ))}
                            </div>
                        </div>
                    )}
                </div>
            </div>
        </Layout>
    );
}
