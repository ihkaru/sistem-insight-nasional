# Master Kode Wilayah 10-Digit Kab. Mempawah (Crosswalk Kemendagri `61.02` vs BPS `6104`)

- **Total Kemendagri (`wilayah.id`, updated `2025-07-04`):** 67 desa/kelurahan di 9 kecamatan.
- **Total BPS (`emsifa` + Master Wilkerstat `2026_1`):** **67/67 desa/kelurahan (`100% matched`)** di 9 kecamatan (3 desa yang sebelumnya absen di snapshot publik `emsifa` — `Semudun`, `Pentek`, dan `Bum-bun` — dilengkapi resmi dari [`Final_Desa_202616104.geojson`](wilkerstat-2026/Final_Desa_202616104.geojson) hasil unggah & approval provinsi).
- **Perbedaan Ejaan Kritis yang Ditemukan (Wajib Ditangani Coding Agent Sebelum Join):**
  - Kecamatan: `Jongkat` (Kemendagri `61.02.08`) ↔ `SIANTAN` (BPS `6104080`)
  - Desa/Kelurahan: awalan `Sungai ...` (Kemendagri) ↔ `SEI ...` / `SEI.PURUN KECIL` (BPS)
  - Variasi ortografi: `Wajok` vs `Wajo`, `Suak Barangan` vs `Suak Berangan`, `Pak Utan` vs `Pakutan`, `Sambora` vs `Sembora`, `Pasir` vs `P A S I R`.

| No | Kode Kemendagri | Kec. (Kemendagri) | Desa/Kel (Kemendagri) | Kode BPS (emsifa) | Kec. (BPS) | Desa/Kel (BPS) | Status |
|---:|---|---|---|---|---|---|---|
| 1 | `61.02.01.1006` | Mempawah Hilir | Tanjung | `6104100001` | MEMPAWAH HILIR | TANJUNG | `matched` |
| 2 | `61.02.01.1007` | Mempawah Hilir | Tengah | `6104100007` | MEMPAWAH HILIR | TENGAH | `matched` |
| 3 | `61.02.01.1009` | Mempawah Hilir | Terusan | `6104100008` | MEMPAWAH HILIR | TERUSAN | `matched` |
| 4 | `61.02.01.2001` | Mempawah Hilir | Sengkubang | `6104100014` | MEMPAWAH HILIR | SENGKUBANG | `matched` |
| 5 | `61.02.01.2002` | Mempawah Hilir | Penibung | `6104100013` | MEMPAWAH HILIR | PENIBUNG | `matched` |
| 6 | `61.02.01.2003` | Mempawah Hilir | Pasir | `6104100012` | MEMPAWAH HILIR | P A S I R | `matched` |
| 7 | `61.02.01.2013` | Mempawah Hilir | Kuala Secapah | `6104100002` | MEMPAWAH HILIR | KUALA SECAPAH | `matched` |
| 8 | `61.02.01.2015` | Mempawah Hilir | Malikian | `6104100015` | MEMPAWAH HILIR | MALIKIAN | `matched` |
| 9 | `61.02.06.2001` | Toho | Toho Ilir | `6104120009` | TOHO | TOHO ILIR | `matched` |
| 10 | `61.02.06.2002` | Toho | Pak Laheng | `6104120006` | TOHO | PAK LAHENG | `matched` |
| 11 | `61.02.06.2003` | Toho | Kecurit | `6104120008` | TOHO | KECURIT | `matched` |
| 12 | `61.02.06.2004` | Toho | Terap | `6104120007` | TOHO | TERAP | `matched` |
| 13 | `61.02.06.2005` | Toho | Sepang | `6104120005` | TOHO | SEPANG | `matched` |
| 14 | `61.02.06.2006` | Toho | Pak Utan | `6104120004` | TOHO | PAKUTAN | `matched` |
| 15 | `61.02.06.2007` | Toho | Benuang | `6104120003` | TOHO | BENUANG | `matched` |
| 16 | `61.02.06.2008` | Toho | Sambora | `6104120002` | TOHO | SEMBORA | `matched` |
| 17 | `61.02.07.1011` | Sungai Pinyuh | Sungai Pinyuh | `6104090009` | SUNGAI PINYUH | SUNGAI PINYUH | `matched` |
| 18 | `61.02.07.2001` | Sungai Pinyuh | Sungai Rasau | `6104090008` | SUNGAI PINYUH | SUNGAI RASAU | `matched` |
| 19 | `61.02.07.2002` | Sungai Pinyuh | Sungai Bakau Besar Darat | `6104090012` | SUNGAI PINYUH | SEI BAKAU BESAR DARAT | `matched` |
| 20 | `61.02.07.2003` | Sungai Pinyuh | Sungai Purun Kecil | `6104090001` | SUNGAI PINYUH | SEI.PURUN KECIL | `matched` |
| 21 | `61.02.07.2004` | Sungai Pinyuh | Sungai Bakau Besar Laut | `6104090011` | SUNGAI PINYUH | SEI BAKAU BESAR LAUT | `matched` |
| 22 | `61.02.07.2005` | Sungai Pinyuh | Sungai Batang | `6104090010` | SUNGAI PINYUH | SUNGAI BATANG | `matched` |
| 23 | `61.02.07.2006` | Sungai Pinyuh | Peniraman | `6104090003` | SUNGAI PINYUH | PENIRAMAN | `matched` |
| 24 | `61.02.07.2007` | Sungai Pinyuh | Nusapati | `6104090004` | SUNGAI PINYUH | NUSAPATI | `matched` |
| 25 | `61.02.07.2008` | Sungai Pinyuh | Galang | `6104090005` | SUNGAI PINYUH | GALANG | `matched` |
| 26 | `61.02.08.2001` | Jongkat | Wajok Hilir | `6104080003` | SIANTAN | WAJO HILIR | `matched` |
| 27 | `61.02.08.2002` | Jongkat | Sungai Nipah | `6104080001` | SIANTAN | SEI NIPAH | `matched` |
| 28 | `61.02.08.2006` | Jongkat | Peniti Luar | `6104080006` | SIANTAN | PENITI LUAR | `matched` |
| 29 | `61.02.08.2009` | Jongkat | Wajok Hulu | `6104080004` | SIANTAN | WAJO HULU | `matched` |
| 30 | `61.02.08.2010` | Jongkat | Jungkat | `6104080002` | SIANTAN | JUNGKAT | `matched` |
| 31 | `61.02.12.2001` | Sungai Kunyit | Sungai Duri I | `6104110011` | SUNGAI KUNYIT | SEI DURI I | `matched` |
| 32 | `61.02.12.2002` | Sungai Kunyit | Sungai Duri II | `6104110012` | SUNGAI KUNYIT | SEI DURI II | `matched` |
| 33 | `61.02.12.2003` | Sungai Kunyit | Bukit Batu | `6104110009` | SUNGAI KUNYIT | BUKIT BATU | `matched` |
| 34 | `61.02.12.2004` | Sungai Kunyit | Sungai Bundung Laut | `6104110010` | SUNGAI KUNYIT | SEI BUNDUNG LAUT | `matched` |
| 35 | `61.02.12.2005` | Sungai Kunyit | Sungai Kunyit Laut | `6104110006` | SUNGAI KUNYIT | SEI KUNYIT LAUT | `matched` |
| 36 | `61.02.12.2006` | Sungai Kunyit | Sungai Kunyit Dalam | `6104110007` | SUNGAI KUNYIT | SEI KUNYIT DALAM | `matched` |
| 37 | `61.02.12.2007` | Sungai Kunyit | Sungai Kunyit Hulu | `6104110008` | SUNGAI KUNYIT | SUNGAI KUNYIT HULU | `matched` |
| 38 | `61.02.12.2008` | Sungai Kunyit | Sungai Limau | `6104110005` | SUNGAI KUNYIT | SEI LIMAU | `matched` |
| 39 | `61.02.12.2009` | Sungai Kunyit | Sungai Dungun | `6104110004` | SUNGAI KUNYIT | SEI DUNGUN | `matched` |
| 40 | `61.02.12.2010` | Sungai Kunyit | Mendalok | `6104110003` | SUNGAI KUNYIT | MENDALOK | `matched` |
| 41 | `61.02.12.2011` | Sungai Kunyit | Semparong Parit Raden | `6104110002` | SUNGAI KUNYIT | SEMPARONG PARIT RADEN | `matched` |
| 42 | `61.02.12.2012` | Sungai Kunyit | Semudun | `6104110001` | SUNGAI KUNYIT | SEMUDUN | `matched_wilkerstat_2026_1` |
| 43 | `61.02.15.2001` | Segedong | Peniti Besar | `6104081005` | SEGEDONG | PENITI BESAR | `matched` |
| 44 | `61.02.15.2002` | Segedong | Sungai Purun Besar | `6104081003` | SEGEDONG | SEI PURUN BESAR | `matched` |
| 45 | `61.02.15.2003` | Segedong | Parit Bugis | `6104081004` | SEGEDONG | PARIT BUGIS | `matched` |
| 46 | `61.02.15.2004` | Segedong | Peniti Dalam I | `6104081001` | SEGEDONG | PENITI DALAM I | `matched` |
| 47 | `61.02.15.2005` | Segedong | Peniti Dalam II | `6104081006` | SEGEDONG | PENITI DALAM II | `matched` |
| 48 | `61.02.15.2006` | Segedong | Sungai Burung | `6104081002` | SEGEDONG | SEI BURUNG | `matched` |
| 49 | `61.02.16.1001` | Anjongan | Anjungan Melancar | `6104091002` | ANJONGAN | ANJUNGAN MELANCAR | `matched` |
| 50 | `61.02.16.2002` | Anjongan | Anjungan Dalam | `6104091003` | ANJONGAN | ANJUNGAN DALAM | `matched` |
| 51 | `61.02.16.2003` | Anjongan | Kepayang | `6104091006` | ANJONGAN | KEPAYANG | `matched` |
| 52 | `61.02.16.2004` | Anjongan | Pak Bulu | `6104091004` | ANJONGAN | PAK BULU | `matched` |
| 53 | `61.02.16.2005` | Anjongan | Dema | `6104091005` | ANJONGAN | DEMA | `matched` |
| 54 | `61.02.17.2001` | Sadaniang | Sekabuk | `6104121002` | SADANIANG | SEKABUK | `matched` |
| 55 | `61.02.17.2002` | Sadaniang | Pentek | `6104121001` | SADANIANG | PENTEK | `matched_wilkerstat_2026_1` |
| 56 | `61.02.17.2003` | Sadaniang | Bum-bun | `6104121003` | SADANIANG | BUMBUN | `matched_wilkerstat_2026_1` |
| 57 | `61.02.17.2004` | Sadaniang | Amawang | `6104121004` | SADANIANG | AMAWANG | `matched` |
| 58 | `61.02.17.2005` | Sadaniang | Ansiap | `6104121005` | SADANIANG | ANSIAP | `matched` |
| 59 | `61.02.17.2006` | Sadaniang | Suak Barangan | `6104121006` | SADANIANG | SUAK BERANGAN | `matched` |
| 60 | `61.02.18.1001` | Mempawah Timur | Pulau Pedalaman | `6104101005` | MEMPAWAH TIMUR | PULAU PEDALAMAN | `matched` |
| 61 | `61.02.18.1002` | Mempawah Timur | Pasir Wan Salim | `6104101001` | MEMPAWAH TIMUR | PASIR WAN SALIM | `matched` |
| 62 | `61.02.18.2003` | Mempawah Timur | Antibar | `6104101006` | MEMPAWAH TIMUR | ANTIBAR | `matched` |
| 63 | `61.02.18.2004` | Mempawah Timur | Sejegi | `6104101007` | MEMPAWAH TIMUR | SEJEGI | `matched` |
| 64 | `61.02.18.2005` | Mempawah Timur | Pasir Palembang | `6104101004` | MEMPAWAH TIMUR | PASIR PALEMBANG | `matched` |
| 65 | `61.02.18.2006` | Mempawah Timur | Pasir Panjang | `6104101003` | MEMPAWAH TIMUR | PASIR PANJANG | `matched` |
| 66 | `61.02.18.2007` | Mempawah Timur | Sungai Bakau Kecil | `6104101002` | MEMPAWAH TIMUR | SUNGAI BAKAU KECIL | `matched` |
| 67 | `61.02.18.2008` | Mempawah Timur | Parit Banjar | `6104101008` | MEMPAWAH TIMUR | PARIT BANJAR | `matched` |
