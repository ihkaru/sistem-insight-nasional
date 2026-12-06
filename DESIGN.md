# DESIGN.md — Sistem Insight Nasional (Portal Editorial & Deck 1-Klik)

Dokumen ini mengunci sistem desain antarmuka web publik dan mode paparan (deck 1-klik) pada `sin-server` (`laravel-rust` + `MiniJinja`). Dirancang dengan memadukan disiplin *product design engineering* (*Impeccable*), jurnalisme data (*Our World in Data* / *The Economist*), tata letak figur-utama (*Visual Explainer*), gaya majalah elektronik (*Electronic Magazine × E-Ink*), dan aturan anti-slop.

---

## 1. Identitas Visual & Arah Seni

- **Jangkar Estetika:** *Warm Paper & Policy Editorial* — tenang, berwibawa, nyaman dibaca 10 menit di layar ponsel (tautan WhatsApp), sekaligus tajam dan kontras saat diproyeksikan di ruang rapat Bupati, BPS, OPD, atau Balai Desa.
- **Anti-Slop Keras:** Dilarang menggunakan gradasi biru-ungu generik, *glassmorphism* berlebihan, efek neon/glow, kartu seragam berulang tanpa hierarki, latar grid dekoratif tanpa fungsi, atau *dark mode* paksaan tanpa tombol ganti.

## 2. Sistem Warna (3 Warna Inti + 1 Aksen Editorial)

Seluruh pasangan teks dan latar wajib memenuhi kontras minimum **WCAG AA (`>= 4.5:1`)**:

| Peran | Mode Terang (*Warm Paper*, Default) | Mode Gelap (*Projector Obsidian*, Toggle) | Penggunaan |
|---|---|---|---|
| **Permukaan Utama** | `#F7F4ED` (*Warm Paper*) | `#121517` (*Obsidian Ink*) | Latar halaman agar mata tidak lelah di HP |
| **Permukaan Kartu** | `#FFFEFA` (*Ivory Sheet*) | `#1A1F23` (*Slate Sheet*) | Artikel, tabel, kotak konfirmasi |
| **Garis Pemisah** | `#E2DACB` (*Warm Rule*) | `#2A3138` (*Muted Rule*) | Pembatas halus tanpa bayangan berat |
| **Tinta Utama** | `#171A1C` (*Charcoal Ink*) | `#F2EDE3` (*Warm Chalk*) | Judul dan paragraf utama |
| **Tinta Sekunder** | `#4E565E` (*Slate Muted*) | `#A9B2BA` (*Silver Muted*) | Metadata, sumber, catatan kaki |
| **Primer Institusi** | `#0E4D58` (*Kapuas Deep Teal*) | `#5EB8C7` (*River Teal*) | Tautan, navigasi aktif, struktur bab |
| **Aksen Editorial (Terbatas)** | `#B54524` (*Terracotta Clay*) | `#E2734E` (*Warm Clay*) | Hanya untuk 1 CTA utama (*Mode Paparan*), penanda progres slide, & peringatan kritis |
| **Status Semantik** | Hijau `#1D6A4A` · Kuning `#9A5B13` · Merah `#A12622` | Hijau `#5AC797` · Kuning `#E8B256` · Merah `#F0716B` | Badge `doctor 29/29`, `Mode T1`, & flag anomali |

## 3. Tipografi & Irama Baca

- **Judul Editorial & Sampul Slide:** `Newsreader` (fallback `Georgia, "Times New Roman", serif`), bobot `600`–`700`, *tracking* rapat (`-0.02em`) untuk menghadirkan bobot jurnalistik dan membedakan dari aplikasi SaaS generik.
- **Teks Isi & Antarmuka:** `Plus Jakarta Sans` (fallback `system-ui, -apple-system, sans-serif`), ukuran baca nyaman (`17px` desktop, `16px` ponsel), *line-height* `1.7`, lebar kolom baca optimal maksimal `68ch`.
- **Angka, ID, Tanggal, & Faset SDMX:** `JetBrains Mono` (`font-variant-numeric: tabular-nums`) agar seluruh angka di tabel sejajar secara vertikal dan mudah dibandingkan.
- **Radius Sudut Terukur:** Sudut lembut (`6px` pada input/tombol, `10px` pada panel/kartu) — bukan bentuk kapsul (*pill*) pada setiap elemen.
- **Elevasi Terkendali:** Mayoritas elemen duduk datar dengan garis batas tipis; bayangan lembut hanya dipakai pada bilah aksi melayang atau kartu fokus aktif.

## 4. Aturan Struktural Bernama (*Named Rules*)

1. **The Honesty-First Masthead Rule (`EA-01`, `EA-04`, `RISK-07`):**
   Setiap artikel insight wajib dibuka dengan pita status epistemik yang jelas sebelum paragraf narasi: mode (`T1 Deskriptif` vs `T2 Terkonfirmasi Pakar`), status validasi (`Draf Uji — Menunggu Validasi BPS/OPD`), sumber data, dan tautan 1-klik ke mode paparan.
2. **The One-Source Dual-Mode Rule (*Article ↔ 1-Click Deck*):**
   Satu sumber berkas artikel menghasilkan dua pengalaman tanpa duplikasi isi:
   - **Mode Baca (HP & Laptop):** bacaan vertikal mengalir dengan daftar isi ringkas dan tabel responsif.
   - **Mode Paparan (Deck 1-Klik):** slide horizontal penuh (`←`/`→`, usap layar sentuh, `ESC` pratinjau grid, `P` catatan pembicara, `F` layar penuh, tombol Cetak/PDF).
3. **The Mobile-First Table & Touch Rule:**
   - Setiap tabel dibungkus kontainer gulir horizontal halus agar tidak pernah memicu *horizontal page overflow* pada layar ponsel `360px`.
   - Seluruh tombol, pilihan status konfirmasi, dan tautan navigasi memenuhi target sentuh minimum `44px × 44px`.
   - Transisi menghormati `@media (prefers-reduced-motion: reduce)`.
4. **The Closed-Loop Human Confirmation Rule:**
   Setiap halaman artikel dan slide penutup deck wajib menyediakan **Kartu Konfirmasi & Masukan Lapangan** tanpa wajib login: pilihan penilaian terstruktur (*Layak pakai / Perlu revisi angka / Perlu revisi bahasa / Tambah konteks lapangan*), peran opsional (*BPS / Diskominfo / Bapperida / OPD / Desa / Pimpinan*), dan kotak tulisan bebas. Peringatan larangan menuliskan data pribadi warga/NIK/BNBA (`EA-02`) tampil jelas di atas tombol kirim dan ditegakkan pula oleh validasi server.
