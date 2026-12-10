---
architecture: ../../../../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json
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
- [Ekosistem Sistem Insight Nasional Mempawah To-Be](nodes/eco-mempawah-to-be.md)
- [BPS Kabupaten Mempawah (kab-6102-bps)](nodes/actor-bps-mempawah.md)
- [Diskominfo Mempawah Prakom dan Statistisi (kab-6102-walidata)](nodes/actor-walidata-mempawah.md)
- [Bapperida Kabupaten Mempawah (kab-6102-koordinator-daerah)](nodes/actor-bapperida-mempawah.md)
- [OPD Produsen Data (23 OPD) Lokus BPKAD dan DPMPTSP-UKM (kab-6102-opd-produsen-data)](nodes/actor-opd-mempawah.md)
- [Bupati dan Pimpinan Daerah Mempawah (kab-6102-kepala-daerah)](nodes/actor-kepala-daerah-mempawah.md)
- [Subsistem L2-01 Sumber Data Nasional dan Daerah](nodes/sys-l1-sumber-data-terbuka.md)
- [Subsistem L2-02 Enklave Mikrodata Internal BPS](nodes/sys-l1-enklave-mikro-bps.md)
- [Subsistem L2-03 Hub Coding Agent dan Backend Rust](nodes/sys-l1-hub-agent-dan-backend.md)
- [Subsistem L2-04 Delivery Hilir dan Bukti EPSS 2028](nodes/sys-l1-delivery-hilir-epss.md)

## Relationships
- [Rel To Be Eco Composition](relationships/rel-to-be-eco-composition.md)
- [Rel L1 Opd Publishes Data](relationships/rel-l1-opd-publishes-data.md)
- [Rel L1 Bps Operates Enclave And Hub](relationships/rel-l1-bps-operates-enclave-and-hub.md)
- [Rel L1 Walidata Cooperates Hub](relationships/rel-l1-walidata-cooperates-hub.md)
- [Rel L1 Sumber To Hub](relationships/rel-l1-sumber-to-hub.md)
- [Rel L1 Enklave To Hub](relationships/rel-l1-enklave-to-hub.md)
- [Rel L1 Hub To Delivery](relationships/rel-l1-hub-to-delivery.md)
- [Rel L1 Pimpinan Consumes Delivery](relationships/rel-l1-pimpinan-consumes-delivery.md)
- [Rel L1 Bapperida Consumes Delivery](relationships/rel-l1-bapperida-consumes-delivery.md)
- [Rel L1 Opd Consumes Delivery](relationships/rel-l1-opd-consumes-delivery.md)

## Flows
- [Alur To-Be Pembuktian Nilai Hilir ke Perbaikan Hulu](flows/flow-to-be-hilir-ke-hulu.md)
- [Alur To-Be Resolusi Ganda Makro ke Intervensi Mikro Aman Privasi](flows/flow-to-be-makro-ke-mikro-enklave.md)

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
            <td>1.1.0</td>
        </tr>
        <tr>
            <th>Verified Date</th>
            <td>2026-12-10</td>
        </tr>
        <tr>
            <th>Implementation Status</th>
            <td>portal-and-hub-foundation-live</td>
        </tr>
        <tr>
            <th>Layer</th>
            <td>L1-Context</td>
        </tr>
        <tr>
            <th>Region Code Kemendagri</th>
            <td>61.02</td>
        </tr>
        <tr>
            <th>Region Code Bps</th>
            <td>6104</td>
        </tr>
        <tr>
            <th>Cognitive Budget Max Nodes</th>
            <td>12</td>
        </tr>
        <tr>
            <th>Adrs</th>
            <td>docs/architecture/adr/ADR-0001-arsitektur-bertingkat-calm-l1-l2.md, docs/architecture/adr/ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md, docs/architecture/adr/ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md</td>
        </tr>
        </tbody>
    </table>
</div>

## ADRs
_No ADRs defined._
