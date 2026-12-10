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
                'nodes/actor-kepala-daerah-mempawah',
                'nodes/actor-dprd-mempawah',
                'nodes/actor-bapperida-mempawah',
                'nodes/actor-tpid-mempawah',
                'nodes/actor-opd-mempawah',
                'nodes/actor-inspektorat-mempawah',
                'nodes/web-portal-publik-mempawah',
                'nodes/data-deck-presentasi-1klik',
                'nodes/data-dosier-indikator-12jam',
                'nodes/data-lembar-bahan-tpid',
                'nodes/sys-gerbang-kesiapan-rilis',
                'nodes/data-paket-bukti-epss-2026-2027'
            ],
        },
        {
            type: 'category',
            label: 'Relationships',
            items: [
                'relationships/rel-l2-04-pimpinan-uses-deck-dosier',
                'relationships/rel-l2-04-dprd-reviews-dosier',
                'relationships/rel-l2-04-bapperida-uses-dosier-epss',
                'relationships/rel-l2-04-tpid-uses-lembar',
                'relationships/rel-l2-04-opd-uses-gate-epss',
                'relationships/rel-l2-04-inspektorat-audits-lppd-epss'
            ],
        },
        {
            type: 'category',
            label: 'Flows',
            items: [
                'flows/flow-l2-04-role-portal-and-feedback',
                'flows/flow-l2-04-governance-budget-gate'
            ],
        },
    ],
};

