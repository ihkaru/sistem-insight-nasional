# Skema Data Mikro SE2026 & DTSEN (Database FASIH — Tanpa BNBA)

> **Prinsip Privasi Ketat:** Dokumen ini hanya mencatat struktur tabel, nama kolom analitis, aturan kerahasiaan (NDA / UU PDP), benchmark pengolahan IPAS, dan temuan kualitas lapangan DTSEN yang bersumber dari arsip internal BPS Mempawah (**nol data responden / nol nilai sampel BNBA**).

---

## 1. Struktur 12 Tabel Database FASIH SE2026 & DTSEN

Skema ekstraksi SQLLab FASIH (`tgr_fd68e454`) memodelkan entitas wilayah, rumah tangga/keluarga (`DTSEN`), bangunan, dan unit usaha (`SE2026`):

| Tabel | Jumlah Kolom | Peran Analitik & Tata Kelola |
|---|---:|---|
| `root_table` | `311` | Induk rumah tangga, bangunan tempat tinggal/usaha, perumahan (`air_minum_value`, `jns_lantai_value`, `kondisi_lantai_value`), `jumlah_usaha_ditemukan`, hierarki kode wilayah `level_1..10_full_code`. |
| `se2026_nested` | `275` | Profil mikro unit usaha: klasifikasi KBLI, NIB, badan usaha, sertifikasi halal/BPOM, digitalisasi & online, pendapatan, biaya, dan aset. |
| `nested_dtsen_var` | `120` | Profil mikro Anggota Rumah Tangga (ART): pendidikan (`ijazah_value`), ketenagakerjaan (`status_kerja_value`), pendapatan pekerjaan & usaha. |
| `nested_dtsen` | `70` | Kaitan rumah tangga/keluarga DTSEN terhadap kepemilikan usaha (`art_ada_usaha_value`) dan kondisi domisili (`alamat_dn_value`). |
| `kp_nested` | `56` | Rincian komoditas/kegiatan produksi lanjutan di tingkat unit pencacahan. |
| `nested_meteran` | `50` | Rincian utilitas/meteran listrik pada unit bangunan. |
| `pair_label_value_1` & `pair_label_value_0` | `43` & `42` | Pasangan kode-label terstruktur untuk variabel kategorikal multi-entri dan level akar. |
| `base_table_assignment` | `82` | Status tugas lapangan, *approval* pengawas/admin (`assignment_status_alias`), serta metadata mutakhir pencacahan. |
| `base_table_assignment_responsibility` | `26` | Histori alokasi pengawas/pencacah (*tidak dipublikasikan ke luar*). |
| `base_table_assignment_history` | `12` | Jejak audit waktu & catatan (*remark*) perubahan status tugas. |
| `base_table_user_allocation_new` | `5` | Peta alokasi wilayah operasional internal per `region_id`. |

---

## 2. Variabel Kunci Intervensi Mikro (Non-PII Aggregation Ready)

Setelah diolah di **Zona Internal BPS** dan diagregasi ke unit spasial **`Sub-SLS` / `Desa` / `Kecamatan`** (`level_1..6_full_code`) atau klaster sektor, kolom berikut menjadi bahan baku langsung *insight* kebijakan daerah:

### A. Lapisan Usaha Mikro (`se2026_nested`)
- **Klasifikasi & Formalitas Usaha:** `kategori` / `kategori_2025`, `kbli_value` / `kbli_akhir`, `badan_usaha_value`, `punya_nib_value`, `tidak_nib_value`, `cek_nib` → *targeting* penerbitan NIB bagi `DPMPTSPKUKM` & `Disperindagnaker`.
- **Kepatuhan Produk & UMKM:** `halal_value`, `belum_halal`, `belum_bpom` → daftar prioritas desa/klaster KBLI untuk pendampingan sertifikasi Halal BPJPH & izin edar BPOM.
- **Digitalisasi Usaha:** `digital_value`, `internet_value`, `internet_pesanan_value`, `internet_produksi_value`, `internet_distribusi_value`, `internet_beli_value`, `internet_promosi_value`, `pendapatan_online` → pemetaan kesenjangan adopsi *e-commerce* antar-kecamatan.
- **Kinerja Ekonomi & Nilai Tambah:** `nilai_pendapatan`, `nilai_pendapatan_bln`, `pendapatan_lain`, `biaya_produksi`, `biaya_pembelian`, `aset_usaha_thn`, `aset_lain_thn`.
- **Ketenagakerjaan Usaha (`PML/Utama`):** `cek_tk_bayar_pml_value`, `cek_tk_jk_pml_value` → struktur serapan tenaga kerja formal/informal per sektor.

### B. Lapisan Sosial-Ekonomi Rumah Tangga & Individu (`nested_dtsen`, `nested_dtsen_var`, `root_table`)
- **Pendidikan & Ketenagakerjaan ART:** `ijazah_value`, `status_kerja_value`, `pendapatan_pekerjaan_value`, `pendapatan_usaha_value`, `nilai_pend_pekerjaan`, `nilai_pend_lain`, `ec_art_pendapatan` → penajaman sasaran pengurangan pengangguran terbuka (**TPT**) & pelatihan kerja.
- **Kesejahteraan & Lingkungan Hunian:** `air_minum_value`, `jns_lantai_value`, `kondisi_lantai_value` → pasangan analitik intervensi *stunting* (`Dinkes-PPKB`) dan RTLH (`Disperkimtan`).

---

## 3. Tata Kelola NDA, Pengolahan IPAS, & Quality Gate DTSEN

1. **Kepatuhan NDA FASIH-DATA (10 Klausul Direktorat SIS & UU 27/2022 PDP):**
   - Seluruh data mikro yang dapat mengidentifikasi individu/rumah tangga/usaha (*by-name-by-address*, NIK, koordinat unit, alamat usaha) bersifat **rahasia statistik**.
   - Dilarang diungkap ke pihak luar, disimpan di repositori Git publik/portofolio, maupun dikirim ke model LLM eksternal; hanya hasil olahan teragregasi atau zona terotorisasi BPS yang boleh mengalir keluar.
2. **Tahapan Pengolahan IPAS (*Integrated Processing & Analysis System*):**
   - Berjalan pada **GSBPM 3.2** (*Pengklasifikasian & Pengkodean*), **3.3** (*Reviu & Validasi*), dan **3.4** (*Edit & Imputasi*).
   - Benchmark kewajaran makro-mikro **Rasio Nilai Tambah terhadap Output (`NT/Output`)** SE2026: **`0,5063`** (acuan PDB 2025) dan **`0,5243`** (acuan Tabel IO 2020) — anomali nilai tambah negatif wajib diaudit ulang di rincian pendapatan vs pengeluaran.
3. **Pelajaran Kualitas Prelist DTSEN–CETAR Kalbar (Anti-Bias Cakupan):**
   - Audit matching prelist DTSEN desil `< 7` terhadap Regsosek CETAR di Kalbar mencatat `7.509` KK tidak ditemukan (`6.662` hasil filter IPDS Provinsi, dengan `27,6%` / `1.839` KK ternyata memiliki titik koordinat di CETAR).
   - Sebanyak `29,6%` (`1.972` KK) berisiko kualitas karena catatan petugas kosong (`27,2%` / `1.810` KK) atau tautologi (`2,4%` / `162` KK). Implikasi arsitektural: mesin insight **wajib menyertakan skor cakupan (*non-response / coverage note*)** saat menurunkan sasaran dari DTSEN.
