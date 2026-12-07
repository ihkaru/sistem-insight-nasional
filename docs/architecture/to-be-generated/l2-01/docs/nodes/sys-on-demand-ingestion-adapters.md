---
architecture: ../../../../../../architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-on-demand-ingestion-adapters
id: "sys-on-demand-ingestion-adapters"
title: "Adaptor Ingesti Terjadwal Deteksi Last-Update dan Normalizer"
---

# Adaptor Ingesti Terjadwal Deteksi Last-Update dan Normalizer

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-on-demand-ingestion-adapters</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Adaptor Ingesti Terjadwal Deteksi Last-Update dan Normalizer</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Konektor sinkronisasi Rust terjadwal &amp; inkremental (sin-core::sync + source_watermarks + sin-server schedule:work &amp; queue:work) dengan mekanisme cek last_update tiap sumber (BPS last_update, CKAN metadata_modified + ETag/Last-Modified, DSSD max lastupdate, DJPK conditional GET, yt-api-gateway SHA-256) untuk bulk ingest DSSD 6102, Bank Oneda 426 dataset/23 OPD (blokir PII EA-02 &amp; auto-unpivot), WebAPI BPS 6104/6100, DJPK SIKD 14/05, dan FTS dokumen.</td>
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
                                if-adapters-in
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
  <img src="_diagrams/sys-on-demand-ingestion-adapters-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
