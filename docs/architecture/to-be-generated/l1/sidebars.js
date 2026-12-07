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
                'nodes/eco-mempawah-to-be',
                'nodes/actor-bps-mempawah',
                'nodes/actor-walidata-mempawah',
                'nodes/actor-bapperida-mempawah',
                'nodes/actor-opd-mempawah',
                'nodes/actor-kepala-daerah-mempawah',
                'nodes/sys-l1-sumber-data-terbuka',
                'nodes/sys-l1-enklave-mikro-bps',
                'nodes/sys-l1-hub-agent-dan-backend',
                'nodes/sys-l1-delivery-hilir-epss'
            ],
        },
        {
            type: 'category',
            label: 'Relationships',
            items: [
                'relationships/rel-to-be-eco-composition',
                'relationships/rel-l1-opd-publishes-data',
                'relationships/rel-l1-bps-operates-enclave-and-hub',
                'relationships/rel-l1-walidata-cooperates-hub',
                'relationships/rel-l1-sumber-to-hub',
                'relationships/rel-l1-enklave-to-hub',
                'relationships/rel-l1-hub-to-delivery',
                'relationships/rel-l1-pimpinan-consumes-delivery',
                'relationships/rel-l1-bapperida-consumes-delivery',
                'relationships/rel-l1-opd-consumes-delivery'
            ],
        },
        {
            type: 'category',
            label: 'Flows',
            items: [
                'flows/flow-to-be-hilir-ke-hulu',
                'flows/flow-to-be-makro-ke-mikro-enklave'
            ],
        },
    ],
};

