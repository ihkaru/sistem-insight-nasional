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
                'nodes/sys-se2026-fasih-ipas',
                'nodes/sys-dtsen-bps',
                'nodes/data-wilkerstat-mempawah-2026',
                'nodes/sys-sdc-enclave-aggregator',
                'nodes/data-agregat-spasial-aman',
                'nodes/data-audit-privasi-enklave'
            ],
        },
        {
            type: 'category',
            label: 'Relationships',
            items: [
                'relationships/rel-l2-02-bps-runs-enclave',
                'relationships/rel-l2-02-se2026-to-sdc',
                'relationships/rel-l2-02-dtsen-to-sdc',
                'relationships/rel-l2-02-wilkerstat-to-sdc',
                'relationships/rel-l2-02-sdc-to-agregat',
                'relationships/rel-l2-02-sdc-to-audit'
            ],
        },
    ],
};

