---
architecture: ../../../../../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json
url-to-local-file-mapping: ../../../../../../architecture/url-mapping.json
node-id: sys-l1-sumber-data-terbuka
id: "sys-l1-sumber-data-terbuka"
title: "Subsistem L2-01 Sumber Data Nasional dan Daerah"
---

# Subsistem L2-01 Sumber Data Nasional dan Daerah

## Details
<div class="table-container">
    <table>
        <tbody>
        <tr>
            <th>Unique Id</th>
            <td>sys-l1-sumber-data-terbuka</td>
        </tr>
        <tr>
            <th>Name</th>
            <td>Subsistem L2-01 Sumber Data Nasional dan Daerah</td>
        </tr>
        <tr>
            <th>Description</th>
            <td>Lapis sumber data makro, sektoral, harga pangan, dan fiskal resmi (WebAPI BPS, Bank Oneda CKAN, SIPD DSSD, DJPK, SP2KP, RPJMD) melalui jalur sah bebas bypass WAF.</td>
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
                                if-l1-sumber-snapshot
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
  <img src="_diagrams/sys-l1-sumber-data-terbuka-1.svg" alt="Diagram 1" />
</p>

## Controls
_No controls defined._

## Metadata
<p class="empty-message">No metadata defined.</p>
