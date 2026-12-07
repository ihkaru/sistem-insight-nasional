---
architecture: ../../../../../architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json
url-to-local-file-mapping: ../../../../../architecture/url-mapping.json
id: index
title: Welcome to CALM Documentation
sidebar_position: 1
slug: /
---

# Welcome to CALM Documentation

This documentation is generated from the **CALM Architecture-as-Code** model.

## High Level Architecture
<p align="center">
  <img src="_diagrams/index-1.svg" alt="Diagram 1" />
</p>

## Nodes
- [WebAPI dan SDMX BPS](nodes/sys-webapi-bps.md)
- [Portal Satu Data Bank Oneda CKAN](nodes/sys-bank-oneda-mempawah.md)
- [SIPD-RI e-Walidata DSSD](nodes/sys-sipd-ewalidata.md)
- [SIKD dan Portal DJPK Kemenkeu](nodes/sys-sikd-kemenkeu.md)
- [SP2KP Kemendag Endpoint Publik](nodes/sys-sp2kp-kemendag.md)
- [Portal Satu Data Provinsi Kalbar](nodes/sys-portal-sdi-kalbar.md)
- [Gateway Transkrip YouTube (yt-api-gateway)](nodes/sys-yt-api-gateway.md)
- [Tabel 3.3 Target RPJMD 2025-2029](nodes/data-rpjmd-2025-2029-target.md)
- [Adaptor Ingesti Terjadwal Deteksi Last-Update dan Normalizer](nodes/sys-on-demand-ingestion-adapters.md)
- [Snapshot Data Publik Terkurasi dan Deterministik](nodes/data-snapshot-terkurasi.md)

## Relationships
- [Rel L2 01 Webapi To Adapters](relationships/rel-l2-01-webapi-to-adapters.md)
- [Rel L2 01 Oneda To Adapters](relationships/rel-l2-01-oneda-to-adapters.md)
- [Rel L2 01 Sipd To Adapters](relationships/rel-l2-01-sipd-to-adapters.md)
- [Rel L2 01 Djpk To Adapters](relationships/rel-l2-01-djpk-to-adapters.md)
- [Rel L2 01 Sp2kp To Adapters](relationships/rel-l2-01-sp2kp-to-adapters.md)
- [Rel L2 01 Kalbar To Adapters](relationships/rel-l2-01-kalbar-to-adapters.md)
- [Rel L2 01 Ytgw To Adapters](relationships/rel-l2-01-ytgw-to-adapters.md)
- [Rel L2 01 Rpjmd To Adapters](relationships/rel-l2-01-rpjmd-to-adapters.md)
- [Rel L2 01 Adapters To Snapshot](relationships/rel-l2-01-adapters-to-snapshot.md)

## Flows
_No flows defined._

## Metadata
<div class="table-container">
    <table>
        <thead>
        <tr>
            <th>Key</th>
            <th>Value</th>
        </tr>
        </thead>
        <tbody>
        <tr>
            <th>Version</th>
            <td>1.0.0</td>
        </tr>
        <tr>
            <th>Layer</th>
            <td>L2-Subsystem</td>
        </tr>
        <tr>
            <th>Parent Architecture</th>
            <td>ssn-sdi-mempawah-to-be-l1</td>
        </tr>
        <tr>
            <th>Cognitive Budget Max Nodes</th>
            <td>12</td>
        </tr>
        </tbody>
    </table>
</div>

## ADRs
_No ADRs defined._
