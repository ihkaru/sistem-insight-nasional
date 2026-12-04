# Alur Pemeriksaan Nilai Estimasi dan RSE (Relative Standard Error)

> **Sumber Acuan**: Tim Sosial BPS Kabupaten Mempawah (Najia Helmiah, 19 November 2026).
> **Berkas Visual**: `knowledge/universal/assets/alur_pemeriksaan_nilai_estimasi_dan_rse.jpg`
> **Konteks Penggunaan**: Digunakan dalam penyusunan tabel publikasi survei/Susenas (seperti Publikasi Statistik Kesejahteraan Rakyat / Indikator Kesra) untuk penanganan angka estimasi, sampling error (RSE, SE), dan confidence interval (CI).

---

## 1. Alur Pemeriksaan Nilai Estimasi dan RSE

### Tahap 1: Cek Estimasi
1. **Estimasi TIDAK ADA NILAINYA**:
   - `EST.` = `(-)`
   - `RSE` = `(-)`
   - `SE`, `CI` = `(-)`

2. **Estimasi ADA NILAINYA** -> Lanjut ke **Cek RSE**:
   - **Kategori 1 (RSE ≤ 25%)**: Kualitas estimasi akurat/baik.
     - `EST.` = Nilai apa adanya (`✓`)
     - `RSE` = Nilai apa adanya (`✓`)
     - `SE`, `CI` = Nilai apa adanya (`✓`)
   - **Kategori 2 (25% < RSE ≤ 50%)**: Cukup akurat, perlu kehati-hatian.
     - `EST.` = Nilai apa adanya (`✓`)
     - `RSE` = Nilai apa adanya + Superscript (`✓ + Superscript` / catatan kaki peringatan)
     - `SE`, `CI` = Nilai apa adanya (`✓`)
   - **Kategori 3 (RSE > 50%)**: Kualitas estimasi tidak reliabel untuk dirilis secara langsung.
     - `EST.` = `NA` (Not Available / Tidak Ditampilkan)
     - `RSE` = Nilai apa adanya + Superscript (`✓ + Superscript`)
     - `SE`, `CI` = `(-)`

*Keterangan simbol: `✓` = tuliskan nilai apa adanya.*

---

## 2. Kasus Khusus: Nilai Estimasi = 100

Jika `EST. = 100`, lakukan pengecekan nilai angka `SE` dan `RSE`:
- **Kondisi A (Angka sangat kecil)**:
  - `RSE = 0,00` (sangat kecil) → Ditulis `~0`
  - `SE = 0,00` (sangat kecil) → Ditulis `~0`
- **Kondisi B (Nol mutlak)**:
  - `RSE = nol mutlak` → Ditulis `(-)`
  - `SE = nol mutlak` → Ditulis `(-)`

---

## 3. Kasus Khusus: Nilai Confidence Interval (CI)

Lakukan pengecekan batas bawah dan batas atas CI:
- **Kondisi Batas Bawah / Sangat Kecil**:
  - `CI < 0` atau `CI = 0,00` (sangat kecil) → Ditulis `~0`
- **Kondisi Batas Atas Melebihi 100**:
  - `CI > 100` → Ditulis `100`
