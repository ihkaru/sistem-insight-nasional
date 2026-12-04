---
architecture: ../../../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json
url-to-local-file-mapping: ../../../../architecture/url-mapping.json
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
- [BPS RI (nat-stat-authority)](nodes/actor-bps-pusat.md)
- [Kementerian PPN / Bappenas (nat-sdi-coordinator)](nodes/actor-bappenas-sdi.md)
- [Kementerian Dalam Negeri (nat-home-affairs)](nodes/actor-kemendagri-pusat.md)
- [Badan Informasi Geospasial / BIG (nat-geospatial-authority)](nodes/actor-big-pusat.md)
- [Kementerian Keuangan (nat-fiscal-authority)](nodes/actor-kemenkeu-pusat.md)
- [Kementerian Desa PDT (nat-village-ministry)](nodes/actor-kemendes-pusat.md)
- [BPS Provinsi Kalimantan Barat (prov-61-bps)](nodes/actor-bps-kalbar.md)
- [Diskominfo Provinsi Kalimantan Barat (prov-61-walidata)](nodes/actor-walidata-kalbar.md)
- [BPS Kabupaten Mempawah (kab-6102-bps)](nodes/actor-bps-mempawah.md)
- [Diskominfo Kabupaten Mempawah (kab-6102-walidata)](nodes/actor-walidata-mempawah.md)
- [Bapperida Kabupaten Mempawah (kab-6102-koordinator-daerah)](nodes/actor-bapperida-mempawah.md)
- [OPD Produsen Data Kab. Mempawah - 23 OPD (kab-6102-opd-produsen-data)](nodes/actor-opd-mempawah.md)
- [Kecamatan Walidata Pendukung - 9 Kec (kab-6102-walidata-pendukung-kecamatan)](nodes/actor-kecamatan-mempawah.md)
- [Pemdes dan Kelurahan Kab. Mempawah - 60 Desa dan 7 Kelurahan (desa-6102-pemdes)](nodes/actor-pemdes-mempawah.md)
- [WebAPI BPS (webapi.bps.go.id)](nodes/sys-webapi-bps.md)
- [INDAH — Indonesia Data Hub (indah.bps.go.id)](nodes/sys-indah-bps.md)
- [ROMANTIK v3 (romantik.web.bps.go.id)](nodes/sys-romantik-bps.md)
- [SPESIAL BPS (spesial.web.bps.go.id)](nodes/sys-spesial-bps.md)
- [SIMBATIK / Sistem EPSS BPS (epss.bps.go.id)](nodes/sys-epss-bps.md)
- [DTSEN — Data Tunggal Sosial &amp; Ekonomi Nasional (Inpres 4/2025)](nodes/sys-dtsen-bps.md)
- [SIPD-RI Modul e-Walidata (sipd-ri.kemendagri.go.id)](nodes/sys-sipd-ewalidata.md)
- [Data Mikro Sensus Ekonomi 2026 — FASIH &amp; IPAS BPS Mempawah](nodes/sys-se2026-fasih-ipas.md)
- [Kerangka Spasial &amp; Muatan Wilkerstat 2026_1 Mempawah (6104)](nodes/data-wilkerstat-mempawah-2026.md)
- [Prodeskel &amp; SDGs Desa (Kemendagri &amp; Kemendes)](nodes/sys-prodeskel-sdgs.md)
- [JIGN / Ina-Geoportal BIG (tanahair.indonesia.go.id)](nodes/sys-jign-big.md)
- [SIKD / Portal DJPK Kemenkeu (djpk.kemenkeu.go.id)](nodes/sys-sikd-kemenkeu.md)
- [Portal Satu Data Indonesia Nasional (data.go.id)](nodes/sys-portal-sdi-nasional.md)
- [Portal Satu Data Prov. Kalbar (data.kalbarprov.go.id)](nodes/sys-portal-sdi-kalbar.md)
- [Bank Oneda / Satu Data Kab. Mempawah (satudata.mempawahkab.go.id)](nodes/sys-bank-oneda-mempawah.md)
- [Lampiran Dataset Heterogen OPD (XLSX/CSV/XLS)](nodes/data-mempawah-files.md)
- [JDIH Kabupaten Mempawah (jdih.mempawahkab.go.id)](nodes/sys-jdih-mempawah.md)
- [Ekosistem Data Daerah Kab. Mempawah (As-Is)](nodes/eco-mempawah-as-is.md)

## Relationships
- [Rel Eco Mempawah Composition](relationships/rel-eco-mempawah-composition.md)
- [Rel Pemdes To Kecamatan](relationships/rel-pemdes-to-kecamatan.md)
- [Rel Pemdes To Prodeskel Sdgs](relationships/rel-pemdes-to-prodeskel-sdgs.md)
- [Rel Kecamatan To Walidata](relationships/rel-kecamatan-to-walidata.md)
- [Rel Pemdes To Opd](relationships/rel-pemdes-to-opd.md)
- [Rel Opd To Romantik](relationships/rel-opd-to-romantik.md)
- [Rel Opd To Indah](relationships/rel-opd-to-indah.md)
- [Rel Opd To Bank Oneda](relationships/rel-opd-to-bank-oneda.md)
- [Rel Opd To Sipd Ewalidata](relationships/rel-opd-to-sipd-ewalidata.md)
- [Rel Walidata Operates Bank Oneda And Sipd](relationships/rel-walidata-operates-bank-oneda-and-sipd.md)
- [Rel Bapperida Consumes Sipd And Forum](relationships/rel-bapperida-consumes-sipd-and-forum.md)
- [Rel Bank Oneda Stores Files](relationships/rel-bank-oneda-stores-files.md)
- [Rel Mempawah To Kalbar Harvest](relationships/rel-mempawah-to-kalbar-harvest.md)
- [Rel Kalbar To Nasional Harvest](relationships/rel-kalbar-to-nasional-harvest.md)
- [Rel Sipd To Sdi Nasional](relationships/rel-sipd-to-sdi-nasional.md)
- [Rel Bps Pusat Operates Systems](relationships/rel-bps-pusat-operates-systems.md)
- [Rel Bps Mempawah Pembinaan And Spesial](relationships/rel-bps-mempawah-pembinaan-and-spesial.md)
- [Rel Bps Pusat Operates Se2026](relationships/rel-bps-pusat-operates-se2026.md)
- [Rel Bps Kalbar Coordinates Mempawah](relationships/rel-bps-kalbar-coordinates-mempawah.md)
- [Rel Bappenas Operates Sdi](relationships/rel-bappenas-operates-sdi.md)
- [Rel Kemendagri Operates Sipd Prodeskel](relationships/rel-kemendagri-operates-sipd-prodeskel.md)
- [Rel Kemendes Operates Sdgs](relationships/rel-kemendes-operates-sdgs.md)
- [Rel Big Operates Jign](relationships/rel-big-operates-jign.md)
- [Rel Kemenkeu Operates Sikd](relationships/rel-kemenkeu-operates-sikd.md)
- [Rel Walidata Kalbar Operates Portal](relationships/rel-walidata-kalbar-operates-portal.md)

## Flows
- [Alur As-Is Publikasi Data Sektoral OPD ke Bank Oneda](flows/flow-as-is-publikasi-opd.md)
- [Alur Paralel As-Is DSSD di SIPD-RI Modul e-Walidata (Risiko Input Ganda)](flows/flow-as-is-dssd-sipd-ewalidata.md)
- [Alur As-Is Pembinaan Statistik Sektoral (SPESIAL) &amp; Penilaian EPSS](flows/flow-as-is-pembinaan-epss-spesial.md)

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
            <td>0.3.0-as-is-complete</td>
        </tr>
        <tr>
            <th>Verified Date</th>
            <td>2026-12-04</td>
        </tr>
        <tr>
            <th>Case Study</th>
            <td>Kabupaten Mempawah (Kemendagri 61.02 / BPS 6104)</td>
        </tr>
        <tr>
            <th>Actor Registry</th>
            <td>docs/references/00-index/actor-registry.json</td>
        </tr>
        <tr>
            <th>Ea Principles</th>
            <td>docs/architecture/01-enterprise-architecture-principles.md</td>
        </tr>
        <tr>
            <th>Risk Register</th>
            <td>docs/architecture/02-high-level-risks-and-mitigations.md</td>
        </tr>
        </tbody>
    </table>
</div>

## ADRs
_No ADRs defined._
