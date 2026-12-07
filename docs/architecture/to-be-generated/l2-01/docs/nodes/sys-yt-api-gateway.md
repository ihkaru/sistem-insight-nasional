---
architecture: ../../../../../../architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-yt-api-gateway
id: "sys-yt-api-gateway"
title: "Gateway Transkrip YouTube (yt-api-gateway)"
---

# Gateway Transkrip YouTube (yt-api-gateway)

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-yt-api-gateway</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Gateway Transkrip YouTube (yt-api-gateway)</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Microservice internal teraudit (yt.dvlpid.my.id, ipds6104/yt-api-gateway) dengan rotasi kunci least-used, constant-time auth, dan guard batch untuk menarik transkrip resmi rapat DPR dan bimtek BPS tanpa scraping/bypass.</td>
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
                                if-yt-gateway-rest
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
  <img src="_diagrams/sys-yt-api-gateway-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
