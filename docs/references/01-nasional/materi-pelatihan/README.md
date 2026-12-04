# Materi Pelatihan (PDF PPT & Modul Teknis)

Direktori ini menyimpan hasil ekstraksi Markdown dari slide PDF/PPT pelatihan resmi (EPSS, ROMANTIK, INDAH, SDMX, GSBPM, Desa Cantik, dan Forum Satu Data).

## Konvensi Penamaan File
- `<tahun>-<penyelenggara>-<topik-singkat>.md`
  - Contoh: `2025-bps-pembinaan-epss-38-indikator.md`
  - Contoh: `2025-bps-workshop-sdmx-dsd-dataflow.md`
  - Contoh: `2026-bps-mempawah-bimtek-romantik-indah.md`

## Aturan Ekstraksi
- Gunakan ekstraksi VLM (`agy-doc-extract` atau parser PDF terstruktur) untuk PDF berbasis slide/gambar agar tabel dan diagram alur tidak rusak.
- Cantumkan di header setiap file: sumber file asli, penyelenggara, tanggal materi, dan ringkasan poin actionable bagi coding agent.
