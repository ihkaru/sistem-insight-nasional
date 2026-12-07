---
architecture: ../../../../../architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json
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
- [Statistisi Terotorisasi BPS Mempawah (kab-6102-bps)](nodes/actor-bps-mempawah.md)
- [Mikrodata SE2026 Level Kabupaten](nodes/sys-se2026-fasih-ipas.md)
- [Mikrodata DTSEN Internal Terotorisasi](nodes/sys-dtsen-bps.md)
- [Kerangka Spasial Wilkerstat 2026_1](nodes/data-wilkerstat-mempawah-2026.md)
- [Mesin Agregasi dan Statistical Disclosure Control](nodes/sys-sdc-enclave-aggregator.md)
- [Paket Agregat Spasial Bebas BNBA](nodes/data-agregat-spasial-aman.md)
- [Log Audit Pelepasan Agregat Enklave](nodes/data-audit-privasi-enklave.md)

## Relationships
- [Rel L2 02 Bps Runs Enclave](relationships/rel-l2-02-bps-runs-enclave.md)
- [Rel L2 02 Se2026 To Sdc](relationships/rel-l2-02-se2026-to-sdc.md)
- [Rel L2 02 Dtsen To Sdc](relationships/rel-l2-02-dtsen-to-sdc.md)
- [Rel L2 02 Wilkerstat To Sdc](relationships/rel-l2-02-wilkerstat-to-sdc.md)
- [Rel L2 02 Sdc To Agregat](relationships/rel-l2-02-sdc-to-agregat.md)
- [Rel L2 02 Sdc To Audit](relationships/rel-l2-02-sdc-to-audit.md)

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
            <th>Privacy Zone</th>
            <td>Zona-1-Restricted-BPS</td>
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
