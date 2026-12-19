---
architecture: ../../../../../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: db-central-sdmx-gsbpm
id: "db-central-sdmx-gsbpm"
title: "Database Sentral SDMX Plus Konteks GSBPM dan Provenance"
---

# Database Sentral SDMX Plus Konteks GSBPM dan Provenance

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>db-central-sdmx-gsbpm</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Database Sentral SDMX Plus Konteks GSBPM dan Provenance</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Persisten sentral Unified Multi-Model PostgreSQL 16 v2.2 (24 tabel FK ketat) menyimpan observasi SDMX+ bitemporal JSONB+GIN + RSE/CI, registri watermark last_update tiap sumber (source_watermarks), hierarki wilayah temporal geo_units, dokumen PDF full-text tsvector, graf relasi entity_links, validasi GSBPM/EPSS, konfirmasi publik EA-02, autentikasi pengembang &amp; sesi (auth_users, auth_sessions, auth_recovery_tokens), siklus API key v2 (api_keys), tiket insiden (auth_incidents), audit log imutabel (auth_audit_logs), dan provenance W3C PROV-O.</td>
        </tr>
        <tr>
            <th>Node Type</th>
            <td>database</td>
        </tr>
        </tbody>
    </table>
</div>

## Interfaces
<p class="empty-message">No interfaces defined.</p>

## Related Nodes
<p align="center">
  <img src="_diagrams/db-central-sdmx-gsbpm-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
