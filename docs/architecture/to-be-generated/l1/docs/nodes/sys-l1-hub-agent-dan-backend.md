---
architecture: ../../../../../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-l1-hub-agent-dan-backend
id: "sys-l1-hub-agent-dan-backend"
title: "Subsistem L2-03 Hub Coding Agent dan Backend Rust"
---

# Subsistem L2-03 Hub Coding Agent dan Backend Rust

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-l1-hub-agent-dan-backend</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Subsistem L2-03 Hub Coding Agent dan Backend Rust</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Zona 2 dapur produksi Hub-and-Spoke live di Coolify: Cargo workspace 3-crate (sin-core dengan SSoT catalog/taxonomy/timeline, sin-cli Agent-Ready, sin-server laravel-rust 0.2.0 + Inertia Svelte 5 + Vite 8), PostgreSQL 16 v2, slice Bun, dan gate deterministik UI &lt;&#x3D; 300 baris.</td>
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
                                if-l1-hub-api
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
  <img src="_diagrams/sys-l1-hub-agent-dan-backend-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
