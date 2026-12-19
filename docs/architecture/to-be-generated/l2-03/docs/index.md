---
architecture: ../../../../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json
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
- [Arsitek Sistem BPS Mempawah (kab-6102-bps)](nodes/actor-bps-mempawah.md)
- [Prakom dan Statistisi Diskominfo (kab-6102-walidata)](nodes/actor-walidata-mempawah.md)
- [SSOT Roadmap Konteks Pakar dan Arsip Bronze SHA-256](nodes/data-ssot-repo-dan-bronze.md)
- [Katalog Editorial Taksonomi dan Visualisasi CALM SSoT](nodes/data-ssot-catalog-taxonomy.md)
- [Database Sentral SDMX Plus Konteks GSBPM dan Provenance](nodes/db-central-sdmx-gsbpm.md)
- [Rust Crate sin-core Ingestor Agregator dan Provenance](nodes/sys-sin-core.md)
- [Rust Binary sin-cli Agent-Ready CLI](nodes/sys-sin-cli.md)
- [Rust Backend sin-server laravel-rust 0.2.0](nodes/sys-sin-server.md)
- [Portal Web Inertia.js Svelte 5 dan Vite 8](nodes/web-portal-inertia-svelte.md)
- [Harness Coding Agent dan Custom Skills](nodes/sys-coding-agent-harness.md)
- [Slice Generator Bun TypeScript](nodes/sys-slice-bun-generator.md)
- [Guardrails Deterministik UI VSA dan CALM Anti-Drift](nodes/sys-statistical-guardrails.md)

## Relationships
- [Rel L2 03 Bps Uses Hub](relationships/rel-l2-03-bps-uses-hub.md)
- [Rel L2 03 Walidata Uses Hub](relationships/rel-l2-03-walidata-uses-hub.md)
- [Rel L2 03 Ssot Feeds Core](relationships/rel-l2-03-ssot-feeds-core.md)
- [Rel L2 03 Core Persists Central Db](relationships/rel-l2-03-core-persists-central-db.md)
- [Rel L2 03 Core Powers Cli](relationships/rel-l2-03-core-powers-cli.md)
- [Rel L2 03 Core Powers Server](relationships/rel-l2-03-core-powers-server.md)
- [Rel L2 03 Agent Invokes Cli](relationships/rel-l2-03-agent-invokes-cli.md)
- [Rel L2 03 Agent Runs Generators](relationships/rel-l2-03-agent-runs-generators.md)
- [Rel L2 03 Generators Checked By Guards](relationships/rel-l2-03-generators-checked-by-guards.md)
- [Rel L2 03 Catalog Feeds Core](relationships/rel-l2-03-catalog-feeds-core.md)
- [Rel L2 03 Server Serves Inertia Web](relationships/rel-l2-03-server-serves-inertia-web.md)
- [Rel L2 03 Web Checked By Guards](relationships/rel-l2-03-web-checked-by-guards.md)

## Flows
- [Alur SSoT Katalog Taksonomi CALM ke Portal Web Inertia](flows/flow-l2-03-ssot-web-delivery.md)
- [Alur Otomasi Coding Agent dan Gate Anti-Drift](flows/flow-l2-03-agent-ci-guardrail.md)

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
            <td>1.3.0</td>
        </tr>
        <tr>
            <th>Verified Date</th>
            <td>2026-12-19</td>
        </tr>
        <tr>
            <th>Implementation Status</th>
            <td>live-production</td>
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
            <th>Adrs</th>
            <td>docs/architecture/adr/ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md, docs/architecture/adr/ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md, docs/architecture/adr/ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md, docs/architecture/adr/ADR-0006-autentikasi-developer-portal-siklus-api-key-dan-konsol-admin.md</td>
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
