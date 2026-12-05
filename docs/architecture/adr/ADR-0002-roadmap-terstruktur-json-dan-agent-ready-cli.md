# ADR-0002: Roadmap Terstruktur (`roadmap.json`) dan Prinsip *Agent-Ready CLI*

- **Tanggal:** `2026-12-05`
- **Status:** Diterima
- **Terkait:** [`docs/roadmap/roadmap.json`](../../roadmap/roadmap.json), `EA-09`, `RISK-14`, `RISK-18`, `RISK-19`

## Konteks
Roadmap di `docs/roadmap/phases/*.md` berjumlah lebih dari 100 item `PH-xxxx`. Saat ini manusia dan Coding Agent harus membaca banyak berkas Markdown untuk memilah tugas apa yang hanya bisa dikerjakan manusia, apa yang dapat dieksekusi penuh oleh agen, dan apa yang membutuhkan kolaborasi *hybrid*, serta tugas mana yang sedang terblokir atau mendesak secara tenggat.

## Keputusan
1. Menetapkan **`docs/roadmap/roadmap.json`** sebagai *Single Source of Truth* terstruktur bagi seluruh item roadmap dengan klasifikasi tegas:
   - `executor`: `"human_only"` | `"agent_only"` | `"hybrid"`
   - `human_roles`: daftar peran jabatan (bukan nama orang)
   - `status`: `"done"` | `"todo"` | `"in_progress"` | `"blocked"` | `"deferred"` (untuk Wave 2B *on-demand*)
   - `depends_on`, `deadline_ref` (tautan ke `kalender-tenggat.json`), `goals` (`T0`–`T5`), `pain_points` (`P1`–`P7`), `gate`, `evidence_required`, dan `next_actions`.
2. Merancang CLI khusus repo (**`sin`**) mengikuti prinsip ***Agent-Ready CLI*** (`clig.dev` + *Machine Mode*):
   - `--json` / `--format json|ndjson|table|md` (stdout khusus data bersih, diagnostik hanya ke `stderr`, tanpa warna ANSI saat di-pipe);
   - `--fields` untuk membatasi kolom agar hemat *context window* LLM;
   - `--schema` untuk introspeksi JSON Schema offline;
   - `--dry-run` wajib pada setiap perintah mutasi, disertai `next_actions` dan *semantic exit codes* (`0` OK, `2` error input/validasi, `3` terblokir gate/eviden, `4` drift/basi, `5` error eksternal);
   - disertai berkas skill `.agents/skills/sin-cli/SKILL.md`.

## Alternatif yang Ditolak
- **Parsing regex langsung ke Markdown tiap kali CLI dipanggil:** ditolak karena rapuh terhadap perubahan kalimat dan tidak dapat menyimpan graf dependensi, tautan tenggat, maupun bukti wajib secara ketat.
- **Menaruh roadmap di alat eksternal (Jira/Notion/Trello):** ditolak karena memisahkan rencana dari kode/guard Git dan menambah biaya/friksi (`EA-09`).

## Konsekuensi
- **Positif:** Arsitek (manusia) bisa langsung menarik daftar to-do eksklusif manusia yang paling mendesak dalam 1 perintah; Coding Agent (AGY CLI & Prakom Diskominfo) tidak pernah menganggur atau keliru mengambil tugas manusia.
- **Syarat disiplin:** Sinkronisasi antara `roadmap.json` dan `docs/roadmap/phases/*.md` wajib dijaga otomatis oleh guard/generator.
