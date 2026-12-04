---
architecture: ../../../../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json
url-to-local-file-mapping: ../../../../../architecture/url-mapping.json
node-id: sys-webapi-bps
id: "sys-webapi-bps"
title: "WebAPI BPS (webapi.bps.go.id)"
---

# WebAPI BPS (webapi.bps.go.id)

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-webapi-bps</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>WebAPI BPS (webapi.bps.go.id)</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Layanan RESTful API resmi BPS RI untuk menarik tabel dinamis, variabel, dan indikator strategis per domain wilayah (0000, 6100, 6104).</td>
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
                                if-webapi-bps-rest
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
            <td><b>Url</b></td>
            <td>
                <table class="nested-table">
                        <tbody>
                        <tr>
                            <td><b>Value</b></td>
                            <td>
                                https://webapi.bps.go.id/v1/api/list
                                    </td>
                        </tr>
                        <tr>
                            <td><b>Unique Id</b></td>
                            <td>
                                url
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
  <img src="_diagrams/sys-webapi-bps-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
