---
architecture: ../../../../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json
url-to-local-file-mapping: ../../../../../architecture/url-mapping.json
node-id: sys-tpid-harga-mempawah
id: "sys-tpid-harga-mempawah"
title: "Layanan Analitik Harga TPID Mempawah (harga / harga-api.dvlpid.my.id)"
---

# Layanan Analitik Harga TPID Mempawah (harga / harga-api.dvlpid.my.id)

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-tpid-harga-mempawah</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Layanan Analitik Harga TPID Mempawah (harga / harga-api.dvlpid.my.id)</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Platform TPID Intelligence Core (Laravel 11 + Quasar Vue 3) penarik harian /trx/harga-harian Pasar Sebukit Rama (pasar_id 517), Google Sheets historis, cuaca 7 hari (WeatherService), kalibrasi HET/HAP (het.csv), dan ringkasan AI (/api/tpid/report/*). Status observasi As-Is per 2026-12-04: layanan host publik offline (HTTP 503).</td>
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
            <th>Unique Id</th>
            <th>Host</th>
            <th>Port</th>
        </tr>
        </thead>
        <tbody>
        <tr>
            <td>if-tpid-harga-ui</td>
            <td></td>
            <td></td>
        </tr>
        <tr>
            <td>if-tpid-harga-api</td>
            <td></td>
            <td></td>
        </tr>
        </tbody>
    </table>
</div>

## Related Nodes
<p align="center">
  <img src="_diagrams/sys-tpid-harga-mempawah-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
