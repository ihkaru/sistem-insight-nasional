module.exports = {
    docs: [
        {
            type: 'doc',
            id: 'index',
            label: 'Home',
        },
        {
            type: 'category',
            label: 'Nodes',
            items: [
                'nodes/actor-bps-mempawah',
                'nodes/actor-walidata-mempawah',
                'nodes/data-ssot-repo-dan-bronze',
                'nodes/data-ssot-catalog-taxonomy',
                'nodes/db-central-sdmx-gsbpm',
                'nodes/sys-sin-core',
                'nodes/sys-sin-cli',
                'nodes/sys-sin-server',
                'nodes/web-portal-inertia-svelte',
                'nodes/sys-coding-agent-harness',
                'nodes/sys-slice-bun-generator',
                'nodes/sys-statistical-guardrails'
            ],
        },
        {
            type: 'category',
            label: 'Relationships',
            items: [
                'relationships/rel-l2-03-bps-uses-hub',
                'relationships/rel-l2-03-walidata-uses-hub',
                'relationships/rel-l2-03-ssot-feeds-core',
                'relationships/rel-l2-03-core-persists-central-db',
                'relationships/rel-l2-03-core-powers-cli',
                'relationships/rel-l2-03-core-powers-server',
                'relationships/rel-l2-03-agent-invokes-cli',
                'relationships/rel-l2-03-agent-runs-generators',
                'relationships/rel-l2-03-generators-checked-by-guards',
                'relationships/rel-l2-03-catalog-feeds-core',
                'relationships/rel-l2-03-server-serves-inertia-web',
                'relationships/rel-l2-03-web-checked-by-guards'
            ],
        },
        {
            type: 'category',
            label: 'Flows',
            items: [
                'flows/flow-l2-03-ssot-web-delivery',
                'flows/flow-l2-03-agent-ci-guardrail'
            ],
        },
    ],
};

