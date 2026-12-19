---
architecture: ../../../../../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-sin-server
id: "sys-sin-server"
title: "Rust Backend sin-server laravel-rust 0.2.0"
---

# Rust Backend sin-server laravel-rust 0.2.0

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-sin-server</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Rust Backend sin-server laravel-rust 0.2.0</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Server web dan API REST berbasis laravel-rust 0.2.0 + inertia-laravel-rust 0.1.2 (endpoints publik /api/v1/taxonomy, /api/v1/architecture, /api/v1/public/feedback, /api/v1/auth/* untuk identitas/sesi/API key v2/diagnostik/insiden, endpoints admin /api/v1/admin/auth/*, endpoints terautentikasi /api/v1/timeline, /sources/*, Queue Worker, dan Scheduler inkremental) live di Coolify ThinkStation.</td>
        </tr>
        <tr>
            <th>Node Type</th>
            <td>service</td>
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
                                if-sin-server-http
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
  <img src="_diagrams/sys-sin-server-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
