export type DelayUnit = 'seconds' | 'minutes' | 'hours' | 'days';
export type ConditionOp = 'eq' | 'neq' | 'gt' | 'lt' | 'contains' | 'exists';
export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export type FlowNode =
    | {
          id: string;
          type: 'http_request';
          method: HttpMethod;
          url: string;
          headers?: Record<string, string>;
          body?: string;
      }
    | {
          id: string;
          type: 'delay';
          amount: number;
          unit: DelayUnit;
      }
    | {
          id: string;
          type: 'condition';
          left: string;
          op: ConditionOp;
          right?: string;
      }
    | {
          id: string;
          type: 'approval';
          message: string;
          notify?: string;
          timeout_hours: number;
      }
    | {
          id: string;
          type: 'wait_webhook';
          timeout_hours: number;
      };

export interface FlowGraph {
    version: number;
    nodes: FlowNode[];
}

export interface FlowSummary {
    id: number;
    name: string;
    slug: string;
    description: string | null;
    published_version_id: number | null;
    updated_at: string;
}

export interface FlowDetail {
    id: number;
    name: string;
    slug: string;
    description: string | null;
    draft_graph: FlowGraph;
    published_version_id: number | null;
}

export interface TemplateSummary {
    slug: string;
    name: string;
    description: string;
}

export interface FlowRunSummary {
    id: number;
    source: string;
    created_at: string;
    status?: string;
}
