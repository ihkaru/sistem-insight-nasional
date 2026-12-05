# Transkrip Video Pelatihan & Sosialisasi (YouTube / Webinar)

Direktori ini menyimpan transkrip dan ringkasan terstruktur dari video YouTube resmi (kanal BPS RI, BPS Provinsi/KabKot, Sekretariat Satu Data Indonesia, Kemendagri).

## Konvensi Penamaan File
- `<YYYY-MM-DD>-<kanal>-<judul-singkat>.md`

## Struktur Minimal Setiap File Transkrip
1. **Metadata Video:** Judul, Kanal, URL, Tanggal Tayang, Narasumber.
2. **Ringkasan Konteks Pakar:** Penjelasan tacit knowledge, contoh kasus lapangan, atau interpretasi aturan yang tidak tertulis eksplisit di PDF peraturan.
3. **Transkrip Terverifikasi:** Teks transkrip bertanda waktu (*timestamp*) untuk rujukan langsung oleh coding agent.

## Antrean Video Prioritas (`PH-0010` / `PH-0011`)

| Tanggal | Kanal | Judul Resmi (Terverifikasi `yt-api-gateway`) | URL | Status & Catatan | Relevansi Roadmap |
|---|---|---|---|---|---|
| `2026-11-30` | **TVR PARLEMEN** | KOMISI X DPR RI RAPAT PEMBICARAAN TINGKAT I PANJA RUU TENTANG STATISTIK DENGAN TIM PANJA PEMERINTAH | `https://www.youtube.com/live/qtN657kyp-s` | **`terverifikasi-gateway`** — Diambil resmi melalui layanan internal `yt-api-gateway` (`https://yt.dvlpid.my.id`, `03:08:30`, `21.111` kata, `93` blok 2-menitan) → [`2026-11-30-tvr-parlemen-panja-ruu-statistik-qtN657kyp-s.md`](2026-11-30-tvr-parlemen-panja-ruu-statistik-qtN657kyp-s.md) (terindeks ke PostgreSQL FTS lewat `sin ingest docs` / `sin ingest youtube`). | `PH-0010`, `PH-0011`, `PH-0105`, `PH-0106` |
