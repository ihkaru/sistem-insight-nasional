# Profil Skema Aktual Bank Oneda Mempawah — 23/23 OPD (100% Cakupan)

> **Tanggal Profil:** `2026-12-05` | **Portal:** `https://satudata.mempawahkab.go.id` | **Cakupan:** `23/23` OPD (`100%`), `92/92` berkas CSV/XLSX aktual berhasil diunduh & diprofilkan | **Temuan Header PII/BNBA:** `0`
> **Kaitan:** Menutup celah `GAP-OPD-02` (`sin diversity`), memperluas [`profil-skema-bank-oneda-6-opd-prioritas.md`](profil-skema-bank-oneda-6-opd-prioritas.md), serta menjadi rujukan langsung SOP *Quality Gate* Walidata (`EPSS 40103`) dan `bun run release:gate` (`PH-0036C`).

## 1. Ringkasan Anomali Lintas 23 OPD

| Jenis Anomali Skema | Jumlah Berkas Terdampak | Fase GSBPM | Kode EPSS |
|---|---:|---|---|
| `csv_semicolon_delimiter` | 51 | 5.3 Review & Validate | `20201` |
| `wide_table_needs_unpivot` | 29 | 5.1 Integrate Data | `20501` |
| `empty_spacer_rows` | 10 | 5.3 Review & Validate | `20201 / 20502` |
| `divergent_geo_column_naming_vs_sdi_template` | 9 | 5.2 Classify & Code | `20501` |
| `double_underscore_column_typo` | 8 | 5.2 Classify & Code | `20501 / 40103` |
| `overlong_sentence_column_name` | 6 | 2.2 Design Variable Descriptions | `20501` |
| `column_spelling_typo` | 6 | 5.2 Classify & Code | `40103` |
| `phantom_trailing_empty_columns` | 5 | 5.3 Review & Validate | `40103` |
| `ghost_empty_rows_in_xlsx` | 3 | 5.3 Review & Validate | `40103` |
| `copy_paste_mislabeled_category_column` | 2 | 5.3 Review & Validate | `40103` |
| `download_or_parse_error` | 1 | 7.2 Produce Dissemination Products | `20301` |
| `non_canonical_geo_naming` | 1 | 5.2 Classify & Code | `20501` |

## 2. Matriks Skema & Aktualitas per OPD (23/23)

| # | OPD | Dataset | Resource | Rentang Tahun Judul | Sampel | Ringkasan Temuan Skema |
|---:|---|---:|---:|---|---:|---|
| 1 | **Dinkes-PPKB** | 121 | 1530 | 2019–2025 | 8 | `double_underscore_column_typo` (8), `wide_table_needs_unpivot` (8), `overlong_sentence_column_name` (6), `csv_semicolon_delimiter` (4) |
| 2 | **Distan KPKP** | 65 | 387 | 2019–2023 | 6 | `csv_semicolon_delimiter` (3) |
| 3 | **RSUD dr. Rubini** | 39 | 404 | 2019–2025 | 6 | Bersih pada sampel |
| 4 | **DPMPTSPKUKM** | 25 | 134 | 2019–2025 | 8 | `csv_semicolon_delimiter` (4), `wide_table_needs_unpivot` (4), `empty_spacer_rows` (1), `phantom_trailing_empty_columns` (1) |
| 5 | **Disdikporapar** | 24 | 134 | 2019–2022 | 4 | `csv_semicolon_delimiter` (2) |
| 6 | **Dinsos P3APMPD** | 21 | 58 | 2019–2023 | 4 | `csv_semicolon_delimiter` (3) |
| 7 | **Disperindagnaker** | 20 | 223 | 2019–2025 | 6 | `divergent_geo_column_naming_vs_sdi_template` (6), `csv_semicolon_delimiter` (3), `wide_table_needs_unpivot` (2), `empty_spacer_rows` (1) |
| 8 | **Setda** | 17 | 198 | 2018–2025 | 3 | `csv_semicolon_delimiter` (2), `phantom_trailing_empty_columns` (2), `empty_spacer_rows` (1), `ghost_empty_rows_in_xlsx` (1) |
| 9 | **Dishub-LH** | 13 | 99 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2) |
| 10 | **Dispusip** | 13 | 164 | 2019–2025 | 3 | `divergent_geo_column_naming_vs_sdi_template` (3), `csv_semicolon_delimiter` (2) |
| 11 | **DPUPR** | 10 | 76 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2), `wide_table_needs_unpivot` (1) |
| 12 | **BPBD** | 8 | 64 | 2019–2024 | 3 | `csv_semicolon_delimiter` (2), `wide_table_needs_unpivot` (1) |
| 13 | **Setwan DPRD** | 8 | 102 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2) |
| 14 | **Disperkimtan** | 7 | 58 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2) |
| 15 | **BPPRD** | 6 | 58 | 2019–2025 | 3 | `wide_table_needs_unpivot` (3), `csv_semicolon_delimiter` (2) |
| 16 | **BKPSDM** | 6 | 52 | 2018–2022 | 3 | `wide_table_needs_unpivot` (3), `csv_semicolon_delimiter` (2), `phantom_trailing_empty_columns` (1), `empty_spacer_rows` (1) |
| 17 | **Disdukcapil** | 4 | 28 | 2019–2023 | 3 | `wide_table_needs_unpivot` (3), `csv_semicolon_delimiter` (2) |
| 18 | **Satpol PP** | 4 | 28 | 2019–2022 | 3 | `csv_semicolon_delimiter` (2) |
| 19 | **Inspektorat** | 4 | 28 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2), `download_or_parse_error` (1) |
| 20 | **Bapperida** | 3 | 10 | 2021–2023 | 3 | `wide_table_needs_unpivot` (3), `csv_semicolon_delimiter` (2), `phantom_trailing_empty_columns` (1) |
| 21 | **Bakesbangpol** | 3 | 36 | 2019–2025 | 3 | `csv_semicolon_delimiter` (2), `non_canonical_geo_naming` (1), `wide_table_needs_unpivot` (1) |
| 22 | **BPKAD** | 3 | 19 | 2020–2023 | 6 | `empty_spacer_rows` (6), `column_spelling_typo` (6), `csv_semicolon_delimiter` (3), `copy_paste_mislabeled_category_column` (2), `ghost_empty_rows_in_xlsx` (2) |
| 23 | **Diskominfo** | 2 | 25 | 2019–2025 | 2 | `csv_semicolon_delimiter` (1) |

## 3. Sorotan Aktualitas & Tindak Lanjut Pembinaan 2027

- **OPD mutakhir hingga 2025/2026 (14 OPD):** Dinkes-PPKB (2025), RSUD dr. Rubini (2025), DPMPTSPKUKM (2025), Disperindagnaker (2025), Setda (2025), Dishub-LH (2025), Dispusip (2025), DPUPR (2025), Setwan DPRD (2025), Disperkimtan (2025), BPPRD (2025), Inspektorat (2025), Bakesbangpol (2025), Diskominfo (2025).
- **OPD terhenti `<= 2023` (8 OPD):** Distan KPKP (2023), Disdikporapar (2022), Dinsos P3APMPD (2023), BKPSDM (2022), Disdukcapil (2023), Satpol PP (2022), Bapperida (2023), BPKAD (2023) → prioritas kalender rilis ARC 2027 (`EPSS 20302`).
- **Pagar Privasi (`EA-02`):** Seluruh `92` berkas sampel dari 23 OPD memiliki **`0` temuan kolom PII/BNBA** (seluruhnya tabel agregat aman Zona 2).
- **JSON lengkap (SHA-256, header kolom aktual, & statistik tiap sampel):** [`profil-skema-bank-oneda-23-opd-mempawah.json`](profil-skema-bank-oneda-23-opd-mempawah.json).
