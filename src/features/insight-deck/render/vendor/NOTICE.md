# Pemberitahuan Berkas Vendor

Direktori ini memuat salinan berkas pihak ketiga yang dipakai renderer deck. Renderer tidak membaca apa pun dari luar repo saat build.

| Berkas | Sumber | Lisensi |
|---|---|---|
| `template-swiss.html` | Fork `ihkaru/guizang-ppt-skill` dari `op7418/guizang-ppt-skill` (gaya Swiss) | GNU AGPL-3.0 |
| `motion.min.js` | Paket `motion@11.11.17` (dibundel jsDelivr) yang dibawa bersama templat itu | MIT (lisensi paket `motion`) |

## Yang perlu diketahui

- Berkas `template-swiss.html` berlisensi **GNU Affero General Public License v3.0**. Salinan ini tidak diubah.
- Hasil build (`prototype/deck-indikator-strategis/index.html`) **memuat kode templat tersebut** (gaya, mode penyaji, dan skrip navigasi). Bagian itu tetap tunduk pada AGPL-3.0 bila hasil build dibagikan atau ditayangkan lewat jaringan.
- Kode renderer di luar `vendor/` (`format.ts`, `slides/`, `notes.ts`, `assemble.ts`, `cli.ts`, dan lainnya) ditulis untuk repo ini dan tidak tunduk pada AGPL.
- Templat memuat font dari Google Fonts, ikon dari unpkg, dan menyediakan cadangan Motion One dari jsDelivr. Tanpa jaringan, deck tetap terbaca dengan font sistem dan tanpa animasi masuk.
- Untuk memperbarui salinan, ganti berkas di direktori ini lalu jalankan `bun run deck:build`. Penjaga `deck-html-freshness` akan gagal bila hasil build tidak sesuai dengan templat yang tersalin.
