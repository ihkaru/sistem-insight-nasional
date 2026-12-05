# Playbook Ko-Adopsi Coding Agent *Hub-and-Spoke* (BPS Mempawah ↔ Prakom & Statistisi Diskominfo)

> **Status:** `[DRAF SIAP UJI BERSAMA — BAGIAN AGENT DARI PH-0019Y]`  
> **Tanggal:** `2026-12-05`  
> **Tujuan:** Menjadikan AI Coding Agent sebagai mesin produksi berbiaya rendah (*low-cost, high-impact*) yang dioperasikan bersama oleh **BPS Mempawah** dan fungsional **Pranata Komputer (Prakom) & Statistisi Diskominfo** (*Hub*), sementara **23 OPD non-teknis** (*Spoke*) cukup menerima hasil jadi yang langsung meringankan pekerjaan mereka (`P7`, `RISK-18`, `RISK-19`).

---

## 1. Pembagian Peran *Hub-and-Spoke*

| Peran | Aktor | Yang Dikerjakan | Yang **TIDAK** Perlu Dikerjakan |
|---|---|---|---|
| **Hub (Mesin Produksi Aman)** | Arsitek/Pembina BPS Mempawah + Prakom & Statistisi Diskominfo | Menjalankan CLI `sin`, meng-ingest berkas OPD (`.xlsx`/`.csv`/`.pdf`) setelah dicek bebas data pribadi, membangkitkan lembar TPID, presentasi 1-klik, laporan mutu `sin quality`, dan draf bukti EPSS. | Tidak membangun portal atau aplikasi baru untuk OPD (`EA-09`). |
| **Spoke (Penerima Manfaat)** | 23 OPD Produsen Data & 9 Kecamatan | Menyerahkan berkas rutin seperti biasa ke Bank Oneda/SIPD, mengoreksi lembar bahan/draf `<= 1` jam, dan memakai hasilnya untuk rapat pimpinan/Renja/LKPJ. | **Tidak perlu** belajar terminal, Git, Rust, maupun Coding Agent. |

---

## 2. Tiga Aturan Merah Keamanan Data (`EA-02` — Wajib Sebelum Mulai)

1. **Dilarang keras mengirim data individu (BNBA/PII) ke Coding Agent atau database sentral Zona 2.** Kolom `nik`, `no_kk`, `nama_kk`, `nama_usaha_bang`, `alamat_rinci`, atau identitas akun petugas (`creator`, `*_by_user`) wajib dibuang/diagregasi dulu di Enklave Internal BPS (`Zona 1`). CLI `sin` otomatis memblokir (`exit code 3`) jika pola terlarang terdeteksi.
2. **Dilarang menulis API key atau kata sandi ke berkas repo.** Simpan `base_url` dan `api_key` hanya di konfigurasi lokal pengguna (`~/.config/sin/config.json`, izin `0600`) lewat `sin config set --api-key-stdin`.
3. **Semua angka untuk pimpinan wajib punya label bukti jujur** (`data-publik`, `teks`, `dokumen-lokal`, `praktisi`, atau `hipotesis`) dan melewati pemeriksaan konteks pakar (`sin trace` & `sin query`) sebelum disajikan.

---

## 3. Mulai Cepat untuk Prakom & Statistisi Diskominfo (10 Menit)

### Langkah A — Hubungkan CLI `sin` ke Server `sin-server` (Tanpa Perlu Akses Port PostgreSQL)
```bash
# 1. Simpan URL server Coolify dan API key secara aman (tidak masuk shell history atau Git)
printf '%s' "$SIN_API_KEY" | sin config set \
  --base-url https://sin-api.mempawah.internal \
  --api-key-stdin --json

# 2. Verifikasi koneksi & token diterima server
sin config ping --json
```

### Langkah B — Empat Tugas Harian Paling Berguna
```bash
# 1. Lihat tugas yang siap dikerjakan manusia vs AI pekan ini
sin todo --executor hybrid --ready --fields id,title,priority_tier --json

# 2. Pra-cek mutu berkas XLSX/CSV/PDF dari OPD sebelum tayang di Bank Oneda (offline, aman!)
sin ingest file <berkas_opd.xlsx> \
  --activity act-opd-verifikasi --collector kab-6102-bpkad \
  --tier opd --area 6104 --prefix bpkad.apbd --dry-run --json

# 3. Simpan berkas yang sudah lolos pra-cek ke database sentral PostgreSQL (lewat server API)
sin ingest file <berkas_opd.xlsx> \
  --activity act-opd-verifikasi --collector kab-6102-bpkad \
  --tier opd --area 6104 --prefix bpkad.apbd --json

# 4. Cetak rapor kualitas validasi GSBPM/EPSS untuk bahan Quality Gate Walidata (`40103`)
sin quality --json
```

### Langkah C — Bangkitkan Keluaran Siap Pakai bagi Pimpinan (Slice Bun)
```bash
bun run brief:tpid   # Lembar Bahan TPID Mingguan (SP2KP vs HET/HAP)
bun run deck:build   # Presentasi web 1-klik indikator strategis Mempawah
bun run check:all    # Gerbang keamanan & anti-drift wajib sebelum commit
```

---

## 4. Memakai Agent Skills Berstandar Terbuka (`agentskills.io`)
Repositori ini menyertakan 4 skill siap pakai lintas Coding Agent (AGY CLI, Claude Code, Codex, Cursor, Gemini CLI) di `.agents/skills/` (cermin identik di `.claude/skills/`):
- **`sin-cli`**: mengoperasikan CLI `sin`, konfigurasi `base_url`/`api_key`, kueri PostgreSQL `JSONB`, dan pelacakan `sin trace`.
- **`data-ingestor`**: membangun/menjalankan ingestor baru dari level desa hingga nasional.
- **`calm`**: memelihara peta arsitektur FINOS CALM.
- **`repo-governance`**: menjaga konsistensi dokumen, angka turunan, kutipan hukum, dan portabilitas.

---

## 5. Checklist Uji Coba Bersama (`PH-0019Y` — Diisi Saat Sesi Demo Diskominfo)
- [ ] Prakom/Statistisi Diskominfo berhasil menjalankan `sin config ping --json` dari mesin kerja masing-masing.
- [ ] Uji pra-cek (`--dry-run`) pada minimal 1 berkas aktual BPKAD atau DPMPTSP-UKM dan konfirmasi hasil `sin quality`.
- [ ] Catat kendala, waktu yang dihemat, dan saran perbaikan di [`peta-sponsor-menurut-peran.md`](../pakar-lapangan/peta-sponsor-menurut-peran.md).
