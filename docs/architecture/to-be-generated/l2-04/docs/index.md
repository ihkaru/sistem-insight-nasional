---
architecture: ../../../../../architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json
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
- [Bupati dan Pimpinan Daerah (kab-6102-kepala-daerah)](nodes/actor-kepala-daerah-mempawah.md)
- [DPRD Kabupaten Mempawah (kab-6102-dprd)](nodes/actor-dprd-mempawah.md)
- [Bapperida Mempawah (kab-6102-koordinator-daerah)](nodes/actor-bapperida-mempawah.md)
- [TPID Kabupaten Mempawah (kab-6102-tpid)](nodes/actor-tpid-mempawah.md)
- [OPD Mempawah (23 OPD) Lokus BPKAD dan DPMPTSP-UKM (kab-6102-opd-produsen-data)](nodes/actor-opd-mempawah.md)
- [Inspektorat Daerah Mempawah (kab-6102-inspektorat)](nodes/actor-inspektorat-mempawah.md)
- [Portal Web Publik Lintas Peran dan Tata Kelola](nodes/web-portal-publik-mempawah.md)
- [Mode Paparan Terpadu 1-Klik](nodes/data-deck-presentasi-1klik.md)
- [Dosier 26 Indikator RPJMD dan Protokol 12 Jam](nodes/data-dosier-indikator-12jam.md)
- [Lembar Bahan TPID Mingguan](nodes/data-lembar-bahan-tpid.md)
- [Gerbang Kesiapan Rilis dan Policy Gate EPSS](nodes/sys-gerbang-kesiapan-rilis.md)
- [Paket Bukti Dukung EPSS 2026-2027 &amp; Draf Kebijakan](nodes/data-paket-bukti-epss-2026-2027.md)

## Relationships
- [Rel L2 04 Pimpinan Uses Deck Dosier](relationships/rel-l2-04-pimpinan-uses-deck-dosier.md)
- [Rel L2 04 Dprd Reviews Dosier](relationships/rel-l2-04-dprd-reviews-dosier.md)
- [Rel L2 04 Bapperida Uses Dosier Epss](relationships/rel-l2-04-bapperida-uses-dosier-epss.md)
- [Rel L2 04 Tpid Uses Lembar](relationships/rel-l2-04-tpid-uses-lembar.md)
- [Rel L2 04 Opd Uses Gate Epss](relationships/rel-l2-04-opd-uses-gate-epss.md)
- [Rel L2 04 Inspektorat Audits Lppd Epss](relationships/rel-l2-04-inspektorat-audits-lppd-epss.md)

## Flows
- [Alur Konsumsi Portal Lintas Peran dan Umpan Balik Publik](flows/flow-l2-04-role-portal-and-feedback.md)
- [Alur Tata Kelola UU 28/2026, Verifikasi Renja/RKA, dan Audit LPPD-EPSS](flows/flow-l2-04-governance-budget-gate.md)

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
            <td>1.2.0</td>
        </tr>
        <tr>
            <th>Verified Date</th>
            <td>2026-12-10</td>
        </tr>
        <tr>
            <th>Implementation Status</th>
            <td>web-portal-governance-and-deck-live</td>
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
