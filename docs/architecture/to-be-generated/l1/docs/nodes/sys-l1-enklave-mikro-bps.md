---
architecture: ../../../../../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-l1-enklave-mikro-bps
id: "sys-l1-enklave-mikro-bps"
title: "Subsistem L2-02 Enklave Mikrodata Internal BPS"
---

# Subsistem L2-02 Enklave Mikrodata Internal BPS

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-l1-enklave-mikro-bps</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Subsistem L2-02 Enklave Mikrodata Internal BPS</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Zona 1 terisolasi ber-NDA (UU 16/1997 dan UU PDP 27/2022) untuk SE2026, DTSEN, dan Wilkerstat 2026_1 yang hanya mengeluarkan agregat spasial bebas BNBA berbatas sel minimum.</td>
        </tr>
        <tr>
            <th>Node Type</th>
            <td>system</td>
        </tr>
        </tbody>
    </table>
</div>

## Interfaces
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
            <td><b>Unique Id</b></td>
            <td>
                <table class="nested-table">
                        <tbody>
                        <tr>
                            <td><b>Value</b></td>
                            <td>
                                if-l1-enklave-agregat
                                    </td>
                        </tr>
                        <tr>
                            <td><b>Unique Id</b></td>
                            <td>
                                unique-id
                                    </td>
                        </tr>
                        </tbody>
                    </table>
            </td>
        </tr>
        <tr>
            <td><b>Protocol</b></td>
            <td>
                <table class="nested-table">
                        <tbody>
                        <tr>
                            <td><b>Value</b></td>
                            <td>
                                HTTPS
                                    </td>
                        </tr>
                        <tr>
                            <td><b>Unique Id</b></td>
                            <td>
                                protocol
                                    </td>
                        </tr>
                        </tbody>
                    </table>
            </td>
        </tr>
        </tbody>
    </table>
</div>

## Related Nodes
<p align="center">
  <img src="_diagrams/sys-l1-enklave-mikro-bps-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
