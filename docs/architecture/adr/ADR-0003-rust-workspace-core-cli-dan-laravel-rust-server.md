# ADR-0003: Cargo Workspace Rust 3-Crate (`sin-core`, `sin-cli`, `sin-server` dengan `laravel/rust-framework`)

- **Tanggal:** `2026-12-05`
- **Status:** Diterima
- **Terkait:** [`ADR-0002`](ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`07-prototipe-deck-insight.md`](../07-prototipe-deck-insight.md), `EA-08`, `EA-09`, `RISK-10`

## Konteks
Arsitek menginginkan arsitektur di belakang CLI repo dibangun dengan Rust (memanfaatkan `laravel/rust-framework` / *Laravel for Rust*) dan terpecah bersih agar dapat dipakai sekaligus sebagai **CLI *agent-ready*** maupun **backend web/API** (misalnya untuk API roadmap/kalender, scheduler `watch:external`, serta penyimpan kartu reaksi deck di Coolify pada `07-prototipe-deck-insight.md`).

Namun terdapat dua kendala nyata:
1. `laravel/rust-framework` masih berstatus **beta `0.x`** (berpotensi mengalami perubahan API sebelum `1.0`) dan mensyaratkan **Rust $\ge 1.99$**.
2. AI Coding Agent memanggil CLI secara berulang dalam satu sesi; CLI tidak boleh membayar ongkos boot HTTP server maupun koneksi basis data hanya untuk menyaring `roadmap.json`.

## Keputusan
Menggunakan arsitektur **Hexagonal (*Ports & Adapters*)** dalam satu **Cargo Workspace 3-crate** di bawah `crates/`:
1. **`crates/sin-core` (Pure Rust library, nol dependensi framework web/DB):** memuat model domain, parser & validator `roadmap.json` / `kalender-tenggat.json` / `actor-registry.json`, pemilah `human_only` / `agent_only` / `hybrid`, kalkulator prioritas T-minus & blocker, serta generator JSON Schema.
2. **`crates/sin-cli` (Standalone Agent-Ready CLI binary `sin`):** adapter tipis `clap` langsung di atas `sin-core` dengan startup milidetik dan mode offline penuh untuk AGY CLI dan Prakom/Statistisi Diskominfo.
3. **`crates/sin-server` (Backend Web/API + Console Scheduler berbasis `laravel/rust-framework`):** meng-inject layanan `sin-core` via DI container Laravel (`Inject<T>`) untuk mengekspos REST API (`/api/v1/todos`, `/api/v1/calendar/upcoming`, `/api/v1/deck/reactions`) dan job terjadwal (`#[command]` + `schedule`).

Batas polyglot repositori ditegaskan: **Bun/TypeScript** tetap dipakai untuk `@finos/calm-cli`, slice ringan (`insight-deck`, `indicator-dossier`, `tpid-weekly-brief`), dan build HTML statis; **Rust workspace** dipakai untuk `sin-core`, `sin-cli`, dan `sin-server`.

## Alternatif yang Ditolak
- **Menaruh seluruh logika domain langsung di dalam `laravel/rust-framework`:** ditolak karena mengikat domain inti ke API beta `0.x` (`RISK-10`) dan memperlambat startup CLI.
- **Membangun CLI dan backend secara terpisah di dua bahasa berbeda:** ditolak karena menggandakan logika filter/prioritas dan memicu drift.

## Konsekuensi
- **Positif:** Satu sumber logika (`sin-core`) melayani CLI cepat dan backend `laravel/rust-framework` secara identik; perubahan versi `laravel-rust` terisolasi hanya di `crates/sin-server`.
- **Disiplin `EA-09`:** `sin-core` dan `sin-cli` dibangun terlebih dahulu karena langsung dipakai arsitek & agen hari ini; fitur `sin-server` diperluas bertahap mengikuti validasi pemakai (`PH-0019V`, `PH-0019X`).
