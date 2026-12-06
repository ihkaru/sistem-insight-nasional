# Playbook Operasional *Hub-and-Spoke* Coding Agent: BPS Mempawah ↔ Diskominfo (Pra-Kerja `PH-0019Y`)

> **Status:** Draf operasional siap dibahas dalam obrolan teknis perdana antara **Pembina Data (BPS Kabupaten Mempawah)** dan **Walidata (Prakom & Statistisi Diskominfo Mempawah)**.  
> **Prinsip Utama (`EA-09`, `RISK-18`, `RISK-19`):** 23 OPD **tidak perlu** belajar terminal atau AI Coding Agent. Cukup **Hub kecil** (BPS + Prakom/Statistisi Diskominfo) yang mengoperasikan dapur otomatis, sedangkan 23 OPD menerima hasil jadi yang langsung meringankan pekerjaan rutin mereka.

---

## 1. Pembagian Peran Ringan (Target Total `< 1 Jam / Pekan`)

| Peran | Tanggung Jawab Inti | Frekuensi |
| :--- | :--- | :--- |
| **Pembina Data (BPS Mempawah)** | Validasi metodologi, pengisian Bagian Pakar dosier, konfirmasi RSE/CI survei, & penanggung jawab Enklave Mikro (`SE2026`/`DTSEN` Zona 1). | Mingguan / sesuai rilis |
| **Walidata (Prakom & Statistisi Diskominfo)** | Menjalankan gerbang kualitas rilis OPD sebelum unggah ke Bank Oneda, mengirim rapor perbaikan ke OPD, & mengawal jadwal ARC / Forum SDI. | Mingguan / per unggahan OPD |
| **23 OPD Produsen Data (*Spoke*)** | Mengirim file CSV/XLSX mentah seperti biasa → menerima kartu mutu data + draf narasi siap pakai untuk Renja/LKPJ/EPSS. | Sesuai siklus rutin (0 rapat baru) |

---

## 2. Alur Kerja Harian/Mingguan (5 Perintah Siap Pakai)

Seluruh perintah berjalan terhadap basis data sentral produksi (`https://sin.dvlpid.my.id`) dan repositori lokal tanpa menyentuh data individu/BNBA:

```bash
# 1. Cek kesehatan 29 gate Eurostat/DQAF seluruh basis data sentral (~17 detik)
sin doctor --strict --json

# 2. Lihat daftar anomali terbaru per jenis (untuk umpan balik cepat ke OPD)
sin anomalies --area 6104 --limit 20 --json

# 3. Uji berkas CSV/XLSX kiriman OPD sebelum dipublikasikan ke Bank Oneda (EPSS 20201 & 40103)
bun run release:gate

# 4. Bangkitkan rapor mutu 23 OPD, peta 38 indikator EPSS, & pantauan jeda rilis SRN
bun run scorecard:opd && bun run epss:map && bun run srn:watch

# 5. Bangkitkan paket insight siap baca untuk pimpinan / BPKAD / DPMPTSP-UKM / Dinkes / dll.
bun run insight:brief pimpinan
bun run insight:brief bpkad
```

---

## 3. Aturan Keselamatan Wajib (Tidak Boleh Dilanggar)

1. **Nol PII/BNBA:** Jangan pernah memasukkan file berkolom `NIK`, `Nama`, `No KK`, atau `Alamat` ke repositori, `sin`, maupun LLM eksternal (`DOC-04` & `validateEnclaveAggregatePayload` otomatis memblokirnya).
2. **Nol Klaim Sebab Tanpa Pakar:** Selama dosier masih `kerangka`, semua narasi dibatasi deskriptif (*tren, perbandingan wilayah, selisih target RPJMD*).
3. **Nol Kredensial di Kode:** Kunci API (`BPS_WEBAPI_KEY`, `SIN_API_KEY`) hanya lewat environment/Infisical.
4. **Bahasa Pengguna:** Saat dibawa ke Kepala Dinas/Bupati, hilangkan seluruh istilah teknis kode/CLI dan gunakan bahasa kebijakan BPS & Pemda.
