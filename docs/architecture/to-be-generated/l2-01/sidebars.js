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
                'nodes/sys-webapi-bps',
                'nodes/sys-bank-oneda-mempawah',
                'nodes/sys-sipd-ewalidata',
                'nodes/sys-sikd-kemenkeu',
                'nodes/sys-sp2kp-kemendag',
                'nodes/sys-portal-sdi-kalbar',
                'nodes/sys-yt-api-gateway',
                'nodes/data-rpjmd-2025-2029-target',
                'nodes/sys-on-demand-ingestion-adapters',
                'nodes/data-snapshot-terkurasi'
            ],
        },
        {
            type: 'category',
            label: 'Relationships',
            items: [
                'relationships/rel-l2-01-webapi-to-adapters',
                'relationships/rel-l2-01-oneda-to-adapters',
                'relationships/rel-l2-01-sipd-to-adapters',
                'relationships/rel-l2-01-djpk-to-adapters',
                'relationships/rel-l2-01-sp2kp-to-adapters',
                'relationships/rel-l2-01-kalbar-to-adapters',
                'relationships/rel-l2-01-ytgw-to-adapters',
                'relationships/rel-l2-01-rpjmd-to-adapters',
                'relationships/rel-l2-01-adapters-to-snapshot'
            ],
        },
    ],
};

