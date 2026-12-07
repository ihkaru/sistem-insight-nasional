# TEMPLAT *ADVANCE RELEASE CALENDAR* (ARC) / JADWAL RILIS DATA SEKTORAL OPD TAHUN 2027

> **Status Dokumen:** `[TEMPLAT SIAP KOREKSI — INDIKATOR EPSS 20302]`  
> **Dasar Kebutuhan:** Indikator `20302` (*Pemantauan Ketepatan Waktu Diseminasi*) menuntut adanya **jadwal rilis yang diumumkan di muka** (selaras jadwal pendaftaran ROMANTIK v3) **dan bukti pemantauan realisasi tanggal rilisnya** di Portal Satu Data (Bank Oneda / SIPD e-Walidata).  
> **Prinsip Hemat Biaya:** Cukup berupa satu tabel terbuka yang diumumkan pada halaman organisasi OPD di Bank Oneda dan/atau dipantau otomatis oleh `sin quality --epss 20302` — tanpa membangun aplikasi baru.

---

## Identitas Perangkat Daerah
- **Nama OPD (Produsen Data):** `[Contoh: Badan Pengelola Keuangan dan Aset Daerah (BPKAD) / DPMPTSP-UKM]`
- **Tahun Berlaku Jadwal:** `2027` *(mencakup rilis data tahun referensi 2026 dan berjalan 2027)*
- **Tanggal Penetapan / Pengumuman di Muka:** `[Contoh: Desember 2026 / Januari 2027]`
- **Kanal Publikasi Resmi:** Portal Bank Oneda (`satudata.mempawahkab.go.id`) & SIPD e-Walidata

---

## Matriks Jadwal Rilis & Pemantauan Ketepatan Waktu (*ARC 2027*)

| No | Nama Dataset / Kegiatan Statistik | Kode ROMANTIK *(bila ada)* | Periode Referensi | Jadwal Rilis Terencana *(ARC)* | Tanggal Rilis Aktual *(diisi saat rilis)* | Status Ketepatan Waktu | Alasan Deviasi & Tindak Lanjut *(wajib diisi jika terlambat)* |
|---:|---|---|---|---|---|---|---|
| 1 | *[Contoh BPKAD]* Ringkasan Postur APBD Murni & Perubahan | `[Isi kode]` | TA 2027 | 31 Jan 2027 (Murni) / 31 Okt 2027 (Perubahan) | `[YYYY-MM-DD]` | `[Tepat / Terlambat X hari]` | `—` |
| 2 | *[Contoh BPKAD]* Realisasi Pendapatan & Belanja Daerah (*Unaudited* / *Audited*) | `[Isi kode]` | TA 2026 | 28 Feb 2027 (*Unaudited*) / 30 Jun 2027 (*Audited*) | `[YYYY-MM-DD]` | `[Tepat / Terlambat X hari]` | `—` |
| 3 | *[Contoh DPMPTSP-UKM]* Rekap Penerbitan NIB & Perizinan Berusaha per Kecamatan/KBLI | `[Isi kode]` | Triwulan I–IV 2027 | 20 Apr, 20 Jul, 20 Okt 2027, 20 Jan 2028 | `[YYYY-MM-DD]` | `[Tepat / Terlambat X hari]` | `—` |
| 4 | *[Contoh DPMPTSP-UKM]* Realisasi Investasi PMA/PMDN Kabupaten Mempawah | `[Isi kode]` | Tahun 2026 & Semester I 2027 | 28 Feb 2027 & 31 Agu 2027 | `[YYYY-MM-DD]` | `[Tepat / Terlambat X hari]` | `—` |
| 5 | `[Tambahkan dataset prioritas OPD lainnya]` | `[Isi kode]` | `[Periode]` | `[YYYY-MM-DD]` | `[YYYY-MM-DD]` | `[Tepat / Terlambat]` | `[Keterangan]` |

*Sumber / Rujukan: Templat Jadwal Rilis (ARC 2027) Portal Bank Oneda Kabupaten Mempawah, SIPD e-Walidata, & ROMANTIK v3 BPS.*

---

## Prosedur Pemantauan Singkat (Walidata & Pembina Data)
1. **H-14 sebelum jadwal rilis:** Walidata Daerah (Diskominfo) mengingatkan penanggung jawab data OPD melalui kanal komunikasi rutin (tanpa rapat khusus).
2. **Hari-H rilis:** OPD mengunggah dataset terformat terbuka (`.csv` atau `.xlsx` rapi tanpa sel tergabung di header utama) ke Bank Oneda; Walidata menjalankan pemeriksaan mutu (`05-draf-sop-quality-gate-walidata-diskominfo.md`).
3. **Evaluasi Semesteran:** Rekap persentase ketepatan waktu (`Jumlah rilis tepat waktu / Total jadwal rilis`) disimpan otomatis pada log monitoring sistem (`sin quality --epss 20302`) sebagai bukti dukung objektif EPSS 2028.

---

**Disetujui oleh:**  
Kepala `[Nama OPD]` Kabupaten Mempawah  
*(Tanda tangan & stempel / pengesahan elektronik)*

**Diketahui oleh:**  
Kepala Dinas Komunikasi dan Informatika Kabupaten Mempawah (Walidata Daerah)
