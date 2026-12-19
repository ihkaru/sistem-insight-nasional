mod auth_cmds;
mod config;
mod data_cmds;
mod remote;

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chrono::Datelike;
use clap::{Parser, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
use sin_core::ingest::{
    ingest_api, ingest_core_documents, ingest_dssd_catalog, ingest_file, ingest_mempawah_snapshot,
};
use sin_core::kalbar_ckan::{KalbarCkanSyncOptions, sync_ckan_kalbar};
use sin_core::sync::{
    BpsSyncScope, CkanSyncMode, DEFAULT_YT_GATEWAY_URL, YoutubeIngestRequest,
    check_sources_last_update, ingest_youtube_transcript, sync_bps_with_options,
    sync_ckan_with_options, sync_djpk_all_years, sync_djpk_live,
};
use sin_core::{
    ActivityListResponse, ActorListResponse, AnomalyTriageReport, ApiIngestRequest,
    ArtifactListResponse, CalendarQuery, CalendarReport, CentralStore, CodelistListResponse,
    DEFAULT_SP2KP_PASAR_ID, DbHealthReport, DbSanityReport, DbTablesPreviewReport, DiversityFocus,
    DiversityReport, DoctorFixReport, DoctorReport, DocumentDetailResponse, DocumentListFilter,
    DocumentListResponse, EXIT_OK, EntityLinkInput, ExecutorFilter, FileIngestRequest,
    GeoUnitRecord, GovernanceTier, GraphQueryResult, IndicatorDetailResponse, IndicatorListFilter,
    IndicatorListResponse, IngestReport, IngestionRunListResponse, InsightFeedbackFilter,
    InsightFeedbackInput, InsightFeedbackListResponse, InsightFeedbackRecord,
    InsightFeedbackResolveInput, ProvenanceTrace, QualityReport, QueryFilter, QueryResult,
    RawArtifactRecord, SearchResult, SinError, SinResult, SourceFormat, SourcesCheckReport,
    SourcesCompletenessReport, SourcesFreshnessReport, TimelineQuery, TimelineReport, TodoQuery,
    TodoReport, analyze_data_diversity, mask_items, query_calendar, query_timeline, query_todos,
    sync_bps_national_live, sync_climate_live, sync_commodities_live, sync_dtsen_live,
    sync_external_all_live, sync_fx_monetary_live, sync_sp2kp_live, sync_worldbank_asean_live,
    watch_external_releases,
};

use crate::config::{
    EffectiveConfig, StoredConfig, load_stored_config, normalize_base_url,
    normalize_database_url_opt, read_secret_from_stdin, resolve_config_path,
    resolve_effective_config, save_stored_config,
};
use crate::remote::RemoteClient;

#[derive(Parser)]
#[command(
    name = "sin",
    version,
    about = "Agent-Ready CLI Sistem Insight Nasional — set base_url & api_key, pilah tugas human/agent/hybrid, ingest multi-format, query PostgreSQL JSONB berpasangan konteks, trace provenance, & monitor kualitas GSBPM/EPSS."
)]
struct Cli {
    /// Direktori akar repositori (otomatis dicari ke atas bila dikosongkan).
    #[arg(long, global = true, env = "SIN_REPO_ROOT")]
    repo_root: Option<PathBuf>,

    /// URL dasar server `sin-server` (mis. `https://sin-api.mempawah.go.id`). Aktifkan mode Remote API.
    #[arg(long, global = true)]
    base_url: Option<String>,

    /// API key (`Authorization: Bearer <SIN_API_KEY>`) untuk server `sin-server`.
    #[arg(long, global = true)]
    api_key: Option<String>,

    /// URL PostgreSQL database sentral (`postgres://...`) untuk mode koneksi langsung.
    #[arg(long, global = true)]
    database_url: Option<String>,

    /// Path berkas konfigurasi lokal kustom (default: `~/.config/sin/config.json`).
    #[arg(long, global = true, env = "SIN_CONFIG_PATH")]
    config: Option<PathBuf>,

    /// Paksa mode lokal/direct PostgreSQL walaupun `base_url` tersimpan di berkas config.
    #[arg(long, global = true)]
    local: bool,

    /// Keluaran JSON murni pada stdout (otomatis aktif saat output di-pipe).
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Kelola konfigurasi koneksi CLI (`base_url`, `api_key`, `database_url`) secara aman di luar repo Git.
    Config {
        #[command(subcommand)]
        action: ConfigCommands,
    },

    /// Tampilkan daftar to-do roadmap terpisah: human_only, agent_only, atau hybrid.
    Todo {
        /// Filter eksekutor: all | human | agent | hybrid
        #[arg(long, default_value = "all")]
        executor: String,
        /// Hanya tampilkan tugas yang tidak terblokir dependensi (siap dikerjakan).
        #[arg(long)]
        ready: bool,
        /// Filter gelombang (mis. "Wave 1B", "Wave 2").
        #[arg(long)]
        wave: Option<String>,
        /// Filter prioritas (mis. "P0", "P1").
        #[arg(long)]
        tier: Option<String>,
        /// Filter peran terlibat: semua | pimpinan | walidata | opd | tpid | desa | bps
        #[arg(long)]
        role: Option<String>,
        /// Sertakan item yang sudah selesai.
        #[arg(long)]
        include_done: bool,
        /// Sertakan item on-demand/deferred (Wave 2B).
        #[arg(long)]
        include_deferred: bool,
        /// Batasi kolom JSON pada array items agar hemat token (pisahkan koma).
        #[arg(long)]
        fields: Option<String>,
    },

    /// Tampilkan kalender tenggat resmi lintas peran (Single Source of Truth dari kalender-tenggat.json).
    Calendar {
        /// Filter peran: semua | pimpinan | walidata | opd | tpid | desa | bps
        #[arg(long)]
        role: Option<String>,
        /// Filter kategori siklus (siklus-daerah, sdi-tata-kelola, tpid-harga, rilis-statistik, pembinaan-statistik, rpjmd-target, hukum-horizon)
        #[arg(long)]
        category: Option<String>,
        /// Filter status verifikasi (teks-diarsipkan, dokumen-lokal, sumber-web-sekunder, hipotesis)
        #[arg(long)]
        verification: Option<String>,
        /// Filter jendela waktu (des-2026, rutin, q1-2027, tahunan-2027, horizon)
        #[arg(long)]
        window: Option<String>,
        /// Hanya tampilkan jadwal yang masih perlu konfirmasi tanggal lokal Mempawah.
        #[arg(long)]
        needs_confirmation: bool,
        /// Batasi kolom JSON pada array items agar hemat token (pisahkan koma).
        #[arg(long)]
        fields: Option<String>,
    },

    /// Tampilkan garis waktu terpadu ala Jira (kalender + roadmap, urut end_date naik lalu start_date naik).
    Timeline {
        /// Filter peran: semua | pimpinan | walidata | opd | tpid | desa | bps
        #[arg(long)]
        role: Option<String>,
        /// Filter sumber: all | calendar | human | hybrid | agent
        #[arg(long)]
        source: Option<String>,
        /// Filter label (mis. "Kritis Des 2026", "EPSS & SDI", "Desa Cantik")
        #[arg(long)]
        label: Option<String>,
        /// Sertakan fase roadmap yang sudah selesai.
        #[arg(long)]
        include_done: bool,
        /// Hanya tampilkan item yang perlu konfirmasi tanggal lokal.
        #[arg(long)]
        needs_confirmation: bool,
        /// Tanggal acuan ISO (YYYY-MM-DD) untuk hitung mundur hari.
        #[arg(long)]
        as_of: Option<String>,
        /// Batasi kolom JSON pada array items agar hemat token (pisahkan koma).
        #[arg(long)]
        fields: Option<String>,
    },

    /// Ingest sumber data lintas format (CSV, Excel, PDF, API, Snapshot, Docs FTS, YouTube via yt-api-gateway) dengan provenance penuh.
    Ingest {
        #[command(subcommand)]
        source: IngestCommands,
    },

    /// Sinkronisasi hulu live (WebAPI BPS 6100/6104, DJPK SIKD 14/05, Bank Oneda CKAN 23 OPD) secara idempoten bitemporal.
    Sync {
        #[command(subcommand)]
        target: SyncCommands,
    },

    /// Pantau & cek `last_update` seluruh sumber data (watermark inkremental BPS, CKAN, DSSD, DJPK, YouTube, & dokumen).
    Sources {
        #[command(subcommand)]
        action: SourcesCommands,
    },

    /// Query observasi SDMX+ universal lintas seluruh data ter-ingest (prefix, rentang periode, JSONB dimensions/attributes/facets, keyset pagination, & ekspor CSV/NDJSON).
    Query {
        #[arg(long)]
        indicator: Option<String>,
        /// Filter awalan `indicator_id` (mis. `--prefix sp2kp.`, `--prefix nat.`, `--prefix bps.6104.`).
        #[arg(long)]
        prefix: Option<String>,
        /// Pencarian bebas tidak peka huruf besar/kecil pada `indicator_id`, `indicator_name`, atau nilai teks.
        #[arg(long)]
        q: Option<String>,
        #[arg(long)]
        area: Option<String>,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        period: Option<String>,
        /// Batas awal inklusif periode waktu (mis. `--period-from 2024-01-01` atau `--period-from 2020`).
        #[arg(long)]
        period_from: Option<String>,
        /// Batas akhir inklusif periode waktu (mis. `--period-to 2026-12-31` atau `--period-to 2026`).
        #[arg(long)]
        period_to: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        /// Filter observasi berdasarkan `activity_id` sumber ingest.
        #[arg(long)]
        activity: Option<String>,
        /// Filter observasi berdasarkan `ingestion_run_id`.
        #[arg(long)]
        run_id: Option<String>,
        /// Filter status observasi (mis. `final`, `provisional`, `unavailable_zero`).
        #[arg(long)]
        status: Option<String>,
        /// Filter dimensi fleksibel PostgreSQL JSONB (`key=value`, bisa diulang, mis. `--dim komoditas=Padi`).
        #[arg(long = "dim")]
        dims: Vec<String>,
        /// Filter dimensi fleksibel berbentuk JSON mentah (`--dim-json '{"komoditas":"Padi"}'`).
        #[arg(long)]
        dim_json: Option<String>,
        /// Filter atribut fleksibel PostgreSQL JSONB (`key=value`, bisa diulang, mis. `--attr pasar_nama="Pasar Sebukit Rama"`).
        #[arg(long = "attr")]
        attrs: Vec<String>,
        /// Filter atribut fleksibel berbentuk JSON mentah (`--attr-json '{"scope":"indonesia"}'`).
        #[arg(long)]
        attr_json: Option<String>,
        /// Filter faset semantik kanonis SDMX (`key=value`, bisa diulang, mis. `--facet price_basis=ADHK --facet frequency=quarterly`).
        #[arg(long = "facet")]
        facets: Vec<String>,
        /// Filter faset semantik berbentuk JSON mentah (`--facet-json '{"price_basis":"ADHK","growth_basis":"yoy"}'`).
        #[arg(long)]
        facet_json: Option<String>,
        /// Kueri time-travel bitemporal (`AS OF` RFC3339, mis. `2026-12-05T09:00:00Z`).
        #[arg(long)]
        as_of: Option<String>,
        /// Tampilkan seluruh riwayat revisi (`revision_no = 1, 2, ...`), bukan hanya versi aktif terkini.
        #[arg(long)]
        include_history: bool,
        /// Kecualikan baris yang bertanda peringatan forensik (`attributes.data_quality_flags`).
        #[arg(long)]
        exclude_flagged: bool,
        /// Tampilkan hanya baris yang membawa flag kualitas tertentu (mis. `cross_source_concept_discrepancy`, `upstream_temporal_outlier_mad`).
        #[arg(long)]
        flag: Option<String>,
        /// Opaque keyset cursor dari `next_cursor` halaman sebelumnya.
        #[arg(long)]
        cursor: Option<String>,
        /// Tarik seluruh halaman berurutan secara otomatis mengikuti `next_cursor` (dibatasi `--max-pages`).
        #[arg(long)]
        all_pages: bool,
        /// Batas halaman maksimum saat memakai `--all-pages` (default 20, maks 200).
        #[arg(long, default_value_t = 20)]
        max_pages: usize,
        /// Format keluaran: auto | json | ndjson | csv | table.
        #[arg(long, default_value = "auto")]
        format: String,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        no_context: bool,
        #[arg(long)]
        no_quality: bool,
    },

    /// Temukan & inspeksi seluruh katalog indikator ter-ingest di PostgreSQL (4.500+ indikator lintas BPS, SP2KP, DJPK, CKAN, DSSD).
    Indicators {
        #[command(subcommand)]
        action: IndicatorsCommands,
    },

    /// Telusuri & baca dokumen regulasi, publikasi, dan transkrip ter-ingest beserta chunks FTS-nya.
    Documents {
        #[command(subcommand)]
        action: DocumentsCommands,
    },

    /// Daftar kamus kode resmi (`codelists`: KBKI, COICOP, Wilkerstat, EPSS) dari PostgreSQL.
    Codelists {
        #[arg(long)]
        codelist: Option<String>,
        #[arg(long)]
        q: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },

    /// Daftar seluruh aktivitas statistik terdaftar (`statistical_activities`) dan jumlah artefak Bronze.
    Activities {
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        q: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },

    /// Daftar aktor/instansi pengumpul data (`actors`) lintas 6 tingkatan pemerintahan.
    Actors {
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        role: Option<String>,
        #[arg(long)]
        q: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },

    /// Daftar riwayat eksekusi ingest (`ingestion_runs`) terbaru beserta status dan jumlah baris.
    Runs {
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        activity: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },

    /// Telusuri & inspeksi artefak mentah Bronze (`raw_artifacts`) beserta SHA-256 dan sumber URI.
    Artifacts {
        #[command(subcommand)]
        action: ArtifactsCommands,
    },

    /// Telusur rantai provenance penuh (W3C PROV-O) dari satu obs_id sampai pengumpul data.
    Trace {
        obs_id: String,
    },

    /// Laporan monitoring kualitas validasi GSBPM & kesiapan indikator EPSS.
    Quality {
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        epss: Option<String>,
    },

    /// Audit cepat keragaman data (RPJMD, 23 OPD, DSSD, 67 Desa, sumber multimodal, & DB live) untuk melihat apa yang belum maksimal.
    Diversity {
        /// Fokus audit: all | rpjmd | opd | dssd | desa | sources | db
        #[arg(long, default_value = "all")]
        focus: String,
        /// Sertakan metrik live dari PostgreSQL 16 (observasi per tier, dokumen FTS, graf, & cek gagal).
        #[arg(long)]
        with_db: bool,
    },

    /// Pencarian Full-Text (`tsvector` GIN) lintas dokumen PDF/Perda/SK/dosier dan konteks pakar.
    Search {
        query: String,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: i64,
    },

    /// Kelola & telusuri graf relasi lintas entitas (APBD <-> RPJMD <-> OPD <-> Desa <-> EPSS).
    Graph {
        #[command(subcommand)]
        action: GraphCommands,
    },

    /// Jelajahi atau muat hierarki wilayah temporal (`geo_units`: 1 kab, 9 kec, 67 desa).
    Geo {
        #[command(subcommand)]
        action: GeoCommands,
    },

    /// Kesehatan database persisten PostgreSQL 16, 16-point sanity check (NO DUMMY, provenans 100%, privasi EA-02, bitemporal, watermarks), & pratinjau tabel nyata.
    Db {
        #[command(subcommand)]
        action: DbCommands,
    },

    /// Audit deterministik 24-poin kesiapan data Agent-Ready (kelengkapan, geo_units, privasi EA-02, epistemik EA-04, semantik SDSN, rekonsiliasi lintas-sumber, outlier MAD, batas universal, & struktural) + auto-fix aman (`--fix`).
    Doctor {
        /// Keluar dengan exit code non-zero (3) apabila ada cek critical atau warning yang gagal (ideal untuk CI/CD & gerbang agen).
        #[arg(long)]
        strict: bool,
        /// Jalankan perbaikan deterministik idempoten (geo_units, normalisasi kode wilayah, perbaikan titik ribuan, label epistemik, semantik SDSN, flag forensik) lalu verifikasi ulang.
        #[arg(long)]
        fix: bool,
    },

    /// Triage cepat seluruh anomali sumber data yang terdeteksi Doctor v3 (ringkasan per-flag + daftar baris terdampak untuk tindak lanjut Walidata/BPS/OPD).
    Anomalies {
        /// Filter nama flag (mis. `cross_source_concept_discrepancy`, `upstream_temporal_outlier_mad`, `upstream_percentage_out_of_bounds`).
        #[arg(long)]
        flag: Option<String>,
        /// Filter kode wilayah (mis. `6104`, `6100`).
        #[arg(long)]
        area: Option<String>,
        /// Filter awalan indicator_id (mis. `bps.6100.`, `ckan.`, `dssd.`).
        #[arg(long)]
        indicator: Option<String>,
        #[arg(long, default_value_t = 30)]
        limit: i64,
    },

    /// Tarik, kirim, & tindak lanjuti konfirmasi serta masukan tulisan bebas manusia dari portal editorial (`insight_feedback`).
    Feedback {
        #[command(subcommand)]
        action: FeedbackCommands,
    },

    /// Administrasi akun pengembang, pemulihan sandi, audit log keamanan, & diagnostik API key v2 (`ADR-0006`).
    Auth {
        #[command(subcommand)]
        action: auth_cmds::AuthCommands,
    },

    /// Introspeksi JSON Schema offline untuk agen AI (todo | ingest | query | trace | quality | diversity | db | doctor | anomalies | sources | search | graph | geo).
    Schema {
        target: String,
    },
}

#[derive(Subcommand)]
enum IndicatorsCommands {
    /// Cari & telusuri daftar indikator di PostgreSQL (`--q`, `--prefix`, `--area`, `--tier`, `--with-stats`).
    List {
        #[arg(long)]
        q: Option<String>,
        #[arg(long)]
        prefix: Option<String>,
        #[arg(long)]
        area: Option<String>,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        unit: Option<String>,
        /// Sertakan statistik cakupan (`current_rows`, `min_period`, `max_period`, `areas_count`).
        #[arg(long)]
        with_stats: bool,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Inspeksi detail satu indikator: cakupan waktu, wilayah, kunci JSONB `dimensions`/`attributes`, & contoh data.
    Show {
        indicator_id: String,
        /// Sertakan hingga 10 baris contoh observasi aktif terbaru.
        #[arg(long)]
        with_sample: bool,
    },
}

#[derive(Subcommand)]
enum DocumentsCommands {
    /// Daftar dokumen regulasi, publikasi, dan transkrip ter-ingest di PostgreSQL.
    List {
        #[arg(long)]
        q: Option<String>,
        #[arg(long)]
        doc_type: Option<String>,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        area: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Lihat metadata satu dokumen dan opsional baca potongan teks penuh (`--with-chunks`).
    Show {
        doc_id: String,
        #[arg(long)]
        with_chunks: bool,
        #[arg(long, default_value_t = 50)]
        chunk_limit: i64,
        #[arg(long)]
        chunk_cursor: Option<String>,
    },
}

#[derive(Subcommand)]
enum ArtifactsCommands {
    /// Daftar artefak mentah Bronze terbaru di PostgreSQL.
    List {
        #[arg(long)]
        activity: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        format: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Inspeksi detail satu artefak Bronze berdasarkan `artifact_id`.
    Show {
        artifact_id: String,
    },
}

#[derive(Subcommand)]
enum FeedbackCommands {
    /// Tarik daftar masukan manusia dari web artikel/deck (`--slug`, `--status open|resolved|all`).
    List {
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, default_value = "open")]
        status: String,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    /// Catat masukan tulisan bebas langsung dari terminal (selaras pagar EA-02).
    Submit {
        #[arg(long)]
        slug: String,
        #[arg(long, default_value = "tambah_konteks")]
        verdict: String,
        #[arg(long, default_value = "BPS Mempawah")]
        role: String,
        #[arg(long)]
        org: Option<String>,
        #[arg(long)]
        comment: String,
    },
    /// Tandai masukan sudah ditindaklanjuti setelah artikel/dosier diperbarui.
    Resolve {
        feedback_id: String,
        #[arg(long, default_value = "resolved")]
        status: String,
        #[arg(long)]
        note: Option<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommands {
    /// Tampilkan status watermark `last_update`, jumlah baris, & status cek setiap keluarga sumber data dari PostgreSQL.
    Status {
        #[arg(long)]
        family: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: i64,
    },
    /// Probe ringan `last_update` paralel langsung ke hulu (CKAN created/metadata, BPS 6104/6100 last_update, DJPK 2020..sekarang HEAD, DSSD, snapshot, & 22 dokumen inti) tanpa unduh berat.
    Check {
        /// Keluarga sumber: all | bps | bps_webapi_6100 | ckan | djpk | dssd | snapshot | docs
        #[arg(long, default_value = "all")]
        family: String,
    },
    /// Audit kelengkapan semua tahun/periode per sumber data + verifikasi mekanisme cek `last_update` di setiap sumber.
    Completeness,
}

#[derive(Subcommand)]
enum DbCommands {
    /// Cek kesehatan operasional PostgreSQL 16 (ping latency, ukuran DB, 17 tabel v2, & 7 indeks krusial GIN/bitemporal/FTS).
    Health,
    /// Jalankan 14 sanity check integritas data & invarian NO DUMMY, privasi EA-02, portabilitas URI, bitemporal, & RSE/CI.
    Sanity {
        /// Keluar dengan kode exit 3 (`EXIT_POLICY_OR_GATE_BLOCKED`) jika ada sanity check kritis yang gagal (ideal untuk CI/Coolify).
        #[arg(long)]
        strict: bool,
    },
    /// Tampilkan seluruh 15 tabel beserta jumlah baris dan contoh baris nyata langsung dari PostgreSQL.
    Tables {
        #[arg(long, default_value_t = 3)]
        limit: i64,
    },
}

#[derive(Subcommand)]
enum GraphCommands {
    /// Telusuri relasi graf dari simpul tertentu (`--node indicator:bps.tpt` atau `--node geo:geo-6104`).
    Query {
        #[arg(long)]
        node: Option<String>,
        #[arg(long)]
        relation: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    /// Tautkan dua entitas secara idempoten (mis. `--from subkegiatan:2.09 --relation funds --to indicator:bps.miskin`).
    Link {
        #[arg(long)]
        from: String,
        #[arg(long)]
        relation: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        weight: Option<f64>,
        #[arg(long, default_value = "dokumen-lokal")]
        evidence: String,
        #[arg(long)]
        source_ref: String,
    },
}

#[derive(Subcommand)]
enum GeoCommands {
    /// Daftar unit wilayah temporal (`geo_units`).
    List {
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long, default_value_t = 100)]
        limit: i64,
    },
    /// Muat 78 unit wilayah resmi Kabupaten Mempawah (1 prov, 1 kab, 9 kec, 67 desa) dari Wilkerstat 2026_1.
    Seed,
}

#[derive(Subcommand)]
enum ConfigCommands {
    /// Simpan `base_url`, `api_key`, dan/atau `database_url` ke `~/.config/sin/config.json` (izin 0600).
    Set {
        /// URL dasar server `sin-server` (contoh: `https://sin-api.mempawah.go.id`).
        #[arg(long = "set-base-url", alias = "url")]
        set_base_url: Option<String>,
        /// API key untuk autentikasi Bearer (atau gunakan `--api-key-stdin` agar tidak masuk history shell).
        #[arg(long = "set-api-key", alias = "key")]
        set_api_key: Option<String>,
        /// Baca API key secara aman dari stdin (`echo "$KEY" | sin config set --api-key-stdin`).
        #[arg(long)]
        api_key_stdin: bool,
        /// URL PostgreSQL default (`postgres://...`).
        #[arg(long = "set-database-url", alias = "db")]
        set_database_url: Option<String>,
    },

    /// Tampilkan konfigurasi aktif saat ini (API key & password selalu disamarkan).
    Show,

    /// Hapus nilai dari berkas konfigurasi lokal.
    Unset {
        #[arg(long)]
        clear_base_url: bool,
        #[arg(long)]
        clear_api_key: bool,
        #[arg(long)]
        clear_database_url: bool,
        #[arg(long)]
        all: bool,
    },

    /// Uji koneksi ke `base_url` dan verifikasi validitas `api_key` pada `sin-server`.
    Ping,
}

#[derive(Subcommand)]
enum IngestCommands {
    /// Ingest berkas lokal (CSV, Excel .xlsx/.xls/.ods, PDF, JSON/GeoJSON).
    File {
        path: String,
        #[arg(long)]
        format: Option<String>,
        #[arg(long)]
        activity: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        collector: String,
        #[arg(long, default_value = "kabkot")]
        tier: String,
        #[arg(long, default_value = "6104")]
        area: String,
        #[arg(long, default_value = "sectoral")]
        prefix: String,
        #[arg(long, default_value = "nilai")]
        unit: String,
        #[arg(long, default_value = "hybrid")]
        executor_mode: String,
        #[arg(long)]
        dry_run: bool,
        /// Pada mode Remote API, dorong job ke antrean worker (`queue:work`) alih-alih sinkron.
        #[arg(long)]
        async_job: bool,
    },

    /// Ingest endpoint REST/JSON publik dengan sanitasi PII petugas otomatis.
    Api {
        url: String,
        #[arg(long)]
        activity: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        collector: String,
        #[arg(long, default_value = "nasional")]
        tier: String,
        #[arg(long, default_value = "6104")]
        area: String,
        #[arg(long)]
        indicator: String,
        #[arg(long, default_value = "nilai")]
        unit: String,
        #[arg(long, default_value = "agent_only")]
        executor_mode: String,
        #[arg(long)]
        dry_run: bool,
        /// Pada mode Remote API, dorong job ke antrean worker (`queue:work`) alih-alih sinkron.
        #[arg(long)]
        async_job: bool,
    },

    /// Muat snapshot publik Mempawah (BPS WebAPI 2020-2026 + DJPK + Bank Oneda 23 OPD + 67 Desa & 9 Kec) ke database sentral.
    Snapshot {
        #[arg(
            long,
            default_value = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json"
        )]
        path: String,
        #[arg(long)]
        dry_run: bool,
        /// Pada mode Remote API, dorong job ke antrean worker (`queue:work`) alih-alih sinkron.
        #[arg(long)]
        async_job: bool,
    },

    /// Indeks massal dokumen regulasi inti (PDF + auto OCR fallback), 5 Quick-Win EPSS, & laporan analitis ke Full-Text Search PostgreSQL (`knowledge_documents` & `document_chunks`).
    Docs {
        #[arg(long)]
        dry_run: bool,
        /// Pada mode Remote API, dorong job ke antrean worker (`queue:work`) alih-alih sinkron.
        #[arg(long)]
        async_job: bool,
    },

    /// Bulk ingest seluruh indikator terisi katalog DSSD SIPD e-Walidata Kab. Mempawah (`6102`, 3.087 indikator / 14.309 sel tahunan lintas 50 urusan).
    Dssd {
        /// Hanya simpan sel bernilai non-nol (9.604 sel); default menyimpan seluruh sel terverifikasi termasuk 0 resmi.
        #[arg(long)]
        non_zero_only: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },

    /// Tarik & indeks transkrip video YouTube resmi (rapat DPR/bimtek BPS) lewat microservice `yt-api-gateway` (tanpa scraping/bypass).
    Youtube {
        /// URL atau video_id YouTube (contoh: `https://www.youtube.com/live/qtN657kyp-s` atau `qtN657kyp-s`).
        video: String,
        #[arg(long, env = "YT_GATEWAY_URL", default_value = DEFAULT_YT_GATEWAY_URL)]
        gateway_url: String,
        #[arg(long, env = "YT_GATEWAY_API_KEY")]
        api_key: Option<String>,
        #[arg(long, default_value = "id")]
        languages: String,
        #[arg(long, default_value = "nat-stat-authority")]
        collector: String,
        #[arg(long, default_value = "nasional")]
        tier: String,
        #[arg(long, default_value = "0000")]
        area: String,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
}

#[derive(Subcommand)]
enum SyncCommands {
    /// Tarik indikator WebAPI BPS (`strategic` | `6104` | `6100` | `all`) — dukung `--all-years` (temukan semua tahun tersedia lewat `list/model/th`) + cek `last_update`.
    Bps {
        /// Cakupan sinkronisasi: strategic | 6104 | 6100 | all
        #[arg(long, default_value = "strategic")]
        scope: String,
        #[arg(long, default_value_t = 2020)]
        from_year: i32,
        #[arg(long)]
        to_year: Option<i32>,
        /// Tarik seluruh tahun/periode tersedia tiap variabel lewat endpoint resmi BPS `list/model/th`.
        #[arg(long)]
        all_years: bool,
        /// Abaikan cache watermark `last_update` dan tarik ulang seluruh variabel pada scope terpilih.
        #[arg(long)]
        force: bool,
        /// Batasi jumlah variabel katalog (berguna untuk uji cepat).
        #[arg(long)]
        max_vars: Option<usize>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik realisasi APBD & TKDD Kabupaten Mempawah (`14/05`) langsung dari SIKD DJPK Kemenkeu (satu tahun atau `--all-years` 2020–terkini).
    Djpk {
        #[arg(long)]
        year: Option<i32>,
        /// Tarik semua tahun anggaran tersedia (2020..=tahun berjalan) secara inkremental berdasar watermark.
        #[arg(long)]
        all_years: bool,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Sinkronisasi CKAN Bank Oneda Mempawah (23 OPD / 426 dataset) dengan cek `created`/`ETag` & blokir PII EA-02 (default `all` = semua tahun unik per dataset).
    Ckan {
        /// Mode: metadata | priority | latest | all
        #[arg(long, default_value = "all")]
        mode: String,
        /// Abaikan cache watermark `last_modified` dan unduh ulang resource.
        #[arg(long)]
        force: bool,
        /// Batasi jumlah dataset (berguna untuk uji bertahap).
        #[arg(long)]
        max_datasets: Option<usize>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Sinkronisasi Portal Satu Data Prov. Kalbar (`data.kalbarprov.go.id`) untuk dataset 14 kab/kota & gap RPJMD (IKLH, RTLH, IDSD, Investasi, Stunting, Perkawinan, Mempawah).
    CkanKalbar {
        /// Kata kunci pencarian CKAN Kalbar (kosongkan untuk paket kurasi strategis RPJMD & 14 kab/kota).
        #[arg(long)]
        query: Option<String>,
        /// Batas jumlah dataset yang disinkronkan dalam sekali jalan.
        #[arg(long, default_value_t = 25)]
        limit: usize,
        /// Abaikan cache watermark `last_modified` dan tarik ulang resource.
        #[arg(long)]
        force: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik harga harian SP2KP Kemendag (Pasar Sebukit Rama `pasar_id=517`, bebas PII, bitemporal).
    Sp2kp {
        #[arg(long, default_value_t = DEFAULT_SP2KP_PASAR_ID)]
        pasar_id: u32,
        #[arg(long, default_value_t = 7)]
        lookback_days: i64,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik indikator makro & kesejahteraan nasional BPS RI (`domain=0000`) untuk `/kualitas-pertumbuhan`.
    BpsNational {
        #[arg(long, default_value_t = 2020)]
        from_year: i32,
        #[arg(long)]
        to_year: Option<i32>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Jalankan sensor rilis ringan Disnakertrans Kalbar (UMK) & BRS BPS (`0000`, `6104`, `6100`).
    WatchReleases {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik kurs harian Rupiah (USD/IDR & SGD/IDR ECB/Frankfurter) + BI-Rate & REER resmi (BIS SDMX).
    Fx {
        #[arg(long, default_value_t = 2020)]
        from_year: i32,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik harga komoditas global bulanan World Bank Pink Sheet (CPO, Aluminium, Brent, Karet, Beras, Urea, Batu Bara, Nikel, Emas).
    Commodities {
        #[arg(long, default_value_t = 2015)]
        from_year: i32,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik indeks iklim El Nino/La Nina (NOAA ONI), curah hujan historis Mempawah (Open-Meteo), & prakiraan cuaca 9 kecamatan (BMKG).
    Climate {
        #[arg(long, default_value_t = 2018)]
        from_year: i32,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik pembanding makro ASEAN-5 (Indonesia, Malaysia, Thailand, Vietnam, Filipina) dari World Bank WDI v2.
    Asean {
        #[arg(long, default_value_t = 2015)]
        from_year: i32,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Tarik agregat publik Dashboard DTSEN Desil 1 Kemenko PM (67 desa Mempawah, 9 kec, 14 kab/kota Kalbar, Nasional; otomatis lewati jika `versi_data` belum berubah).
    Dtsen {
        /// Abaikan cache watermark `versi_data` dan tarik ulang seluruh indikator DTSEN.
        #[arg(long)]
        force: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
    /// Jalankan seluruh 5 konektor eksternal resmi sekaligus (FX/BI-Rate + Komoditas + Iklim/BMKG + ASEAN-5 + DTSEN Desil 1).
    External {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        async_job: bool,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let json_mode = cli.json || !std::io::stdout().is_terminal();

    match run(cli, json_mode).await {
        Ok(()) => ExitCode::from(EXIT_OK as u8),
        Err(err) => {
            let code = err.exit_code();
            if json_mode {
                let payload = json!({
                    "ok": false,
                    "error_code": err.code_name(),
                    "exit_code": code,
                    "message": err.to_string(),
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_default()
                );
            } else {
                eprintln!("ERROR [{}]: {}", err.code_name(), err);
            }
            ExitCode::from(code as u8)
        }
    }
}

async fn run(cli: Cli, json_mode: bool) -> SinResult<()> {
    let repo_root = resolve_repo_root(cli.repo_root.as_deref())?;
    let cfg_path = resolve_config_path(cli.config.as_deref());

    // Handle `sin config ...` before resolving remote/db transport so global `--base-url`/`--api-key`
    // can also be passed ergonomically to `sin config set --base-url ... --api-key ...`!
    if let Commands::Config { action } = cli.command {
        return handle_config(
            &cfg_path,
            action,
            cli.base_url.as_deref(),
            cli.api_key.as_deref(),
            cli.database_url.as_deref(),
            cli.local,
            json_mode,
        )
        .await;
    }

    let eff = resolve_effective_config(
        &cfg_path,
        cli.base_url.as_deref(),
        cli.api_key.as_deref(),
        cli.database_url.as_deref(),
        cli.local,
    )?;

    let remote = match eff.base_url.as_deref() {
        Some(url) => Some(RemoteClient::new(url, eff.raw_api_key.as_deref())?),
        None => None,
    };

    match cli.command {
        Commands::Config { .. } => unreachable!(),

        Commands::Todo {
            executor,
            ready,
            wave,
            tier,
            role,
            include_done,
            include_deferred,
            fields,
        } => {
            let filter = TodoQuery {
                executor: ExecutorFilter::parse(&executor)?,
                ready_only: ready,
                wave,
                priority_tier: tier,
                role,
                include_done,
                include_deferred,
            };
            let report = match &remote {
                Some(client) => client.todos(&filter).await?,
                None => query_todos(&repo_root, &filter)?,
            };
            if json_mode {
                let val = serde_json::to_value(&report)?;
                let masked = match fields {
                    Some(f) => {
                        let cols: Vec<String> = f
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        mask_items(&val, &cols)
                    }
                    None => val,
                };
                println!("{}", serde_json::to_string_pretty(&masked)?);
            } else {
                print_todo_human(&report);
            }
        }

        Commands::Calendar {
            role,
            category,
            verification,
            window,
            needs_confirmation,
            fields,
        } => {
            let filter = CalendarQuery {
                role,
                category,
                verification,
                window,
                needs_confirmation_only: needs_confirmation,
            };
            let report = match &remote {
                Some(client) => client.calendar(&filter).await?,
                None => query_calendar(&repo_root, &filter)?,
            };
            if json_mode {
                let val = serde_json::to_value(&report)?;
                let masked = match fields {
                    Some(f) => {
                        let cols: Vec<String> = f
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        mask_items(&val, &cols)
                    }
                    None => val,
                };
                println!("{}", serde_json::to_string_pretty(&masked)?);
            } else {
                print_calendar_human(&report);
            }
        }

        Commands::Timeline {
            role,
            source,
            label,
            include_done,
            needs_confirmation,
            as_of,
            fields,
        } => {
            let filter = TimelineQuery {
                role,
                source,
                label,
                include_done,
                needs_confirmation_only: needs_confirmation,
                as_of,
            };
            let report = match &remote {
                Some(client) => client.timeline(&filter).await?,
                None => query_timeline(&repo_root, &filter)?,
            };
            if json_mode {
                let val = serde_json::to_value(&report)?;
                let masked = match fields {
                    Some(f) => {
                        let cols: Vec<String> = f
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        mask_items(&val, &cols)
                    }
                    None => val,
                };
                println!("{}", serde_json::to_string_pretty(&masked)?);
            } else {
                print_timeline_human(&report);
            }
        }

        Commands::Ingest { source } => {
            let is_dry = match &source {
                IngestCommands::File { dry_run, .. }
                | IngestCommands::Api { dry_run, .. }
                | IngestCommands::Snapshot { dry_run, .. }
                | IngestCommands::Docs { dry_run, .. }
                | IngestCommands::Dssd { dry_run, .. }
                | IngestCommands::Youtube { dry_run, .. } => *dry_run,
            };

            if !is_dry
                && let Some(client) = &remote
            {
                let payload = match source {
                    IngestCommands::Snapshot {
                        path,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "snapshot",
                        "source": path,
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    IngestCommands::Docs { dry_run, async_job } => json!({
                        "kind": "docs",
                        "source": "manifest://core-documents",
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    IngestCommands::Dssd {
                        non_zero_only,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "dssd",
                        "source": if non_zero_only { "non_zero_only" } else { "all" },
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    IngestCommands::Youtube {
                        video,
                        collector,
                        tier,
                        area,
                        dry_run,
                        async_job,
                        ..
                    } => json!({
                        "kind": "youtube_transcript",
                        "source": video,
                        "collector_entity_id": collector,
                        "tier": tier,
                        "ref_area_code": area,
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    IngestCommands::Api {
                        url,
                        activity,
                        name,
                        collector,
                        tier,
                        area,
                        indicator,
                        unit,
                        executor_mode,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "api",
                        "source": url,
                        "activity_id": activity,
                        "activity_name": name.unwrap_or_else(|| activity.clone()),
                        "collector_entity_id": collector,
                        "tier": tier,
                        "ref_area_code": area,
                        "indicator_id": indicator,
                        "indicator_name": indicator,
                        "unit": unit,
                        "executor_mode": executor_mode,
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    IngestCommands::File {
                        path,
                        format,
                        activity,
                        name,
                        collector,
                        tier,
                        area,
                        prefix,
                        unit,
                        executor_mode,
                        dry_run,
                        async_job,
                    } => {
                        let fmt = match format {
                            Some(f) => Some(parse_format(&f)?),
                            None => None,
                        };
                        json!({
                            "kind": "file",
                            "source": path,
                            "format": fmt,
                            "activity_id": activity,
                            "activity_name": name.unwrap_or_else(|| activity.clone()),
                            "collector_entity_id": collector,
                            "tier": tier,
                            "ref_area_code": area,
                            "indicator_id": prefix,
                            "unit": unit,
                            "executor_mode": executor_mode,
                            "dry_run": dry_run,
                            "async_mode": async_job,
                        })
                    }
                };
                let resp = client.dispatch_ingest(&payload).await?;
                if json_mode {
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                } else if resp.get("queued").and_then(Value::as_bool) == Some(true) {
                    println!(
                        "Ingest didorong ke antrean worker `{}` (job_id={})",
                        resp["queue"].as_str().unwrap_or("ingest"),
                        resp["job_id"].as_str().unwrap_or("-")
                    );
                } else if let Ok(report) = serde_json::from_value::<IngestReport>(resp.clone()) {
                    print_ingest_human(&report);
                } else {
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
                return Ok(());
            }

            let store = if is_dry {
                None
            } else {
                Some(CentralStore::connect(&eff.raw_database_url).await?)
            };
            let report = match source {
                IngestCommands::File {
                    path,
                    format,
                    activity,
                    name,
                    collector,
                    tier,
                    area,
                    prefix,
                    unit,
                    executor_mode,
                    dry_run,
                    ..
                } => {
                    let parsed_fmt = match format {
                        Some(f) => Some(parse_format(&f)?),
                        None => None,
                    };
                    let req = FileIngestRequest {
                        path,
                        format: parsed_fmt,
                        activity_name: name.unwrap_or_else(|| activity.clone()),
                        activity_id: activity,
                        collector_entity_id: collector,
                        tier: GovernanceTier::parse(&tier)?,
                        ref_area_code: area,
                        indicator_prefix: prefix,
                        default_unit: unit,
                        executor_mode,
                        dry_run,
                    };
                    ingest_file(store.as_ref(), &req).await?
                }
                IngestCommands::Api {
                    url,
                    activity,
                    name,
                    collector,
                    tier,
                    area,
                    indicator,
                    unit,
                    executor_mode,
                    dry_run,
                    ..
                } => {
                    let req = ApiIngestRequest {
                        url,
                        activity_name: name.unwrap_or_else(|| activity.clone()),
                        activity_id: activity,
                        collector_entity_id: collector,
                        tier: GovernanceTier::parse(&tier)?,
                        ref_area_code: area,
                        indicator_name: indicator.clone(),
                        indicator_id: indicator,
                        unit,
                        executor_mode,
                        dry_run,
                    };
                    ingest_api(store.as_ref(), &req).await?
                }
                IngestCommands::Snapshot { path, dry_run, .. } => {
                    ingest_mempawah_snapshot(store.as_ref(), &repo_root, &path, dry_run).await?
                }
                IngestCommands::Docs { dry_run, .. } => {
                    ingest_core_documents(store.as_ref(), &repo_root, dry_run).await?
                }
                IngestCommands::Dssd {
                    non_zero_only,
                    dry_run,
                    ..
                } => {
                    ingest_dssd_catalog(store.as_ref(), &repo_root, !non_zero_only, dry_run)
                        .await?
                }
                IngestCommands::Youtube {
                    video,
                    gateway_url,
                    api_key,
                    languages,
                    collector,
                    tier,
                    area,
                    dry_run,
                    ..
                } => {
                    let req = YoutubeIngestRequest {
                        video_url_or_id: video,
                        gateway_url,
                        gateway_api_key: api_key,
                        languages,
                        collector_entity_id: collector,
                        tier: GovernanceTier::parse(&tier)?,
                        ref_area_code: area,
                        executor_mode: "agent_only".into(),
                        dry_run,
                    };
                    ingest_youtube_transcript(store.as_ref(), &repo_root, &req).await?
                }
            };
            emit_output(&report, json_mode, print_ingest_human)?;
        }

        Commands::Sync { target } => {
            let is_dry = match &target {
                SyncCommands::Bps { dry_run, .. }
                | SyncCommands::Djpk { dry_run, .. }
                | SyncCommands::Ckan { dry_run, .. }
                | SyncCommands::CkanKalbar { dry_run, .. }
                | SyncCommands::Sp2kp { dry_run, .. }
                | SyncCommands::BpsNational { dry_run, .. }
                | SyncCommands::WatchReleases { dry_run, .. }
                | SyncCommands::Fx { dry_run, .. }
                | SyncCommands::Commodities { dry_run, .. }
                | SyncCommands::Climate { dry_run, .. }
                | SyncCommands::Asean { dry_run, .. }
                | SyncCommands::Dtsen { dry_run, .. }
                | SyncCommands::External { dry_run, .. } => *dry_run,
            };
            let current_year = chrono::Utc::now().year();

            if !is_dry
                && let Some(client) = &remote
            {
                let payload = match target {
                    SyncCommands::Bps {
                        scope,
                        from_year,
                        to_year,
                        all_years,
                        dry_run,
                        async_job,
                        ..
                    } => json!({
                        "kind": "bps_sync",
                        "source": if all_years {
                            format!("{scope}:all")
                        } else {
                            format!("{scope}:{from_year}:{}", to_year.unwrap_or(current_year))
                        },
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Djpk {
                        year,
                        all_years,
                        dry_run,
                        async_job,
                        ..
                    } => json!({
                        "kind": "djpk_sync",
                        "source": if all_years {
                            "all".to_string()
                        } else {
                            year.unwrap_or(current_year).to_string()
                        },
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Ckan {
                        mode,
                        dry_run,
                        async_job,
                        ..
                    } => json!({
                        "kind": "ckan_sync",
                        "source": mode,
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::CkanKalbar {
                        query,
                        limit,
                        force,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "ckan_kalbar_sync",
                        "source": format!(
                            "{}|{}|{}",
                            limit,
                            if force { "force" } else { "inc" },
                            query.unwrap_or_default()
                        ),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Sp2kp {
                        pasar_id,
                        lookback_days,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "sp2kp_sync",
                        "source": format!("{pasar_id}:{lookback_days}"),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::BpsNational {
                        from_year,
                        to_year,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "bps_national_sync",
                        "source": format!("{from_year}:{}", to_year.unwrap_or(current_year)),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::WatchReleases {
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "release_watch",
                        "source": "all",
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Fx {
                        from_year,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "fx_monetary_sync",
                        "source": from_year.to_string(),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Commodities {
                        from_year,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "commodity_sync",
                        "source": from_year.to_string(),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Climate {
                        from_year,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "climate_sync",
                        "source": from_year.to_string(),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Asean {
                        from_year,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "world_bank_asean_sync",
                        "source": from_year.to_string(),
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::Dtsen {
                        force,
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "dtsen_sync",
                        "source": if force { "force" } else { "inc" },
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                    SyncCommands::External {
                        dry_run,
                        async_job,
                    } => json!({
                        "kind": "external_all_sync",
                        "source": "all",
                        "dry_run": dry_run,
                        "async_mode": async_job,
                    }),
                };
                let resp = client.dispatch_ingest(&payload).await?;
                if json_mode {
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                } else if resp.get("queued").and_then(Value::as_bool) == Some(true) {
                    println!(
                        "Sync didorong ke antrean worker `{}` (job_id={})",
                        resp["queue"].as_str().unwrap_or("ingest"),
                        resp["job_id"].as_str().unwrap_or("-")
                    );
                } else if let Ok(report) = serde_json::from_value::<IngestReport>(resp.clone()) {
                    print_ingest_human(&report);
                } else {
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
                return Ok(());
            }

            let store = if is_dry {
                None
            } else {
                Some(CentralStore::connect(&eff.raw_database_url).await?)
            };
            let report = match target {
                SyncCommands::Bps {
                    scope,
                    from_year,
                    to_year,
                    all_years,
                    force,
                    max_vars,
                    dry_run,
                    ..
                } => {
                    let api_key = std::env::var("BPS_WEBAPI_KEY").unwrap_or_default();
                    let parsed_scope = BpsSyncScope::parse(&scope)?;
                    let eff_all_years = all_years || parsed_scope != BpsSyncScope::Strategic;
                    sync_bps_with_options(
                        store.as_ref(),
                        &repo_root,
                        &api_key,
                        parsed_scope,
                        from_year,
                        to_year.unwrap_or(current_year),
                        eff_all_years,
                        force,
                        max_vars,
                        dry_run,
                    )
                    .await?
                }
                SyncCommands::Djpk {
                    year,
                    all_years,
                    force,
                    dry_run,
                    ..
                } => {
                    if all_years {
                        sync_djpk_all_years(
                            store.as_ref(),
                            &repo_root,
                            2020,
                            current_year,
                            force,
                            dry_run,
                        )
                        .await?
                    } else {
                        sync_djpk_live(
                            store.as_ref(),
                            &repo_root,
                            year.unwrap_or(current_year),
                            dry_run,
                        )
                        .await?
                    }
                }
                SyncCommands::Ckan {
                    mode,
                    force,
                    max_datasets,
                    dry_run,
                    ..
                } => {
                    let parsed_mode = CkanSyncMode::parse(&mode)?;
                    sync_ckan_with_options(
                        store.as_ref(),
                        &repo_root,
                        parsed_mode,
                        force,
                        max_datasets,
                        dry_run,
                    )
                    .await?
                }
                SyncCommands::CkanKalbar {
                    query,
                    limit,
                    force,
                    dry_run,
                    ..
                } => {
                    sync_ckan_kalbar(
                        store.as_ref(),
                        &KalbarCkanSyncOptions {
                            query,
                            limit,
                            force,
                            dry_run,
                        },
                    )
                    .await?
                }
                SyncCommands::Sp2kp {
                    pasar_id,
                    lookback_days,
                    dry_run,
                    ..
                } => sync_sp2kp_live(store.as_ref(), pasar_id, lookback_days, dry_run).await?,
                SyncCommands::BpsNational {
                    from_year,
                    to_year,
                    dry_run,
                    ..
                } => {
                    let api_key = std::env::var("BPS_WEBAPI_KEY").unwrap_or_default();
                    sync_bps_national_live(
                        store.as_ref(),
                        &repo_root,
                        &api_key,
                        from_year,
                        to_year.unwrap_or(current_year),
                        dry_run,
                    )
                    .await?
                }
                SyncCommands::WatchReleases { dry_run, .. } => {
                    watch_external_releases(store.as_ref(), dry_run).await?
                }
                SyncCommands::Fx {
                    from_year, dry_run, ..
                } => sync_fx_monetary_live(store.as_ref(), &repo_root, from_year, dry_run).await?,
                SyncCommands::Commodities {
                    from_year, dry_run, ..
                } => sync_commodities_live(store.as_ref(), &repo_root, from_year, dry_run).await?,
                SyncCommands::Climate {
                    from_year, dry_run, ..
                } => sync_climate_live(store.as_ref(), &repo_root, from_year, dry_run).await?,
                SyncCommands::Asean {
                    from_year, dry_run, ..
                } => sync_worldbank_asean_live(store.as_ref(), &repo_root, from_year, dry_run).await?,
                SyncCommands::Dtsen { force, dry_run, .. } => {
                    sync_dtsen_live(store.as_ref(), &repo_root, force, dry_run).await?
                }
                SyncCommands::External { dry_run, .. } => {
                    sync_external_all_live(store.as_ref(), &repo_root, dry_run).await?
                }
            };
            emit_output(&report, json_mode, print_ingest_human)?;
        }

        Commands::Sources { action } => match action {
            SourcesCommands::Status {
                family,
                status,
                limit,
            } => {
                let report = if let Some(client) = &remote {
                    client
                        .sources_freshness(family.as_deref(), status.as_deref(), limit)
                        .await?
                } else {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .sources_freshness_report(family.as_deref(), status.as_deref(), limit)
                        .await?
                };
                emit_output(&report, json_mode, print_sources_freshness_human)?;
            }
            SourcesCommands::Check { family } => {
                let report = if let Some(client) = &remote {
                    client.sources_check(&family).await?
                } else {
                    let store = CentralStore::connect(&eff.raw_database_url).await.ok();
                    let bps_key = std::env::var("BPS_WEBAPI_KEY").ok();
                    check_sources_last_update(
                        store.as_ref(),
                        &repo_root,
                        &family,
                        bps_key.as_deref(),
                    )
                    .await?
                };
                emit_output(&report, json_mode, print_sources_check_human)?;
            }
            SourcesCommands::Completeness => {
                let report = if let Some(client) = &remote {
                    client.sources_completeness().await?
                } else {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store.sources_completeness_report(&repo_root).await?
                };
                emit_output(&report, json_mode, print_sources_completeness_human)?;
            }
        },

        Commands::Query {
            indicator,
            prefix,
            q,
            area,
            tier,
            period,
            period_from,
            period_to,
            collector,
            activity,
            run_id,
            status,
            dims,
            dim_json,
            attrs,
            attr_json,
            facets,
            facet_json,
            as_of,
            include_history,
            exclude_flagged,
            flag,
            cursor,
            all_pages,
            max_pages,
            format,
            limit,
            no_context,
            no_quality,
        } => {
            let parsed_tier = match tier {
                Some(t) => Some(GovernanceTier::parse(&t)?),
                None => None,
            };
            let dimension_filter = build_dimension_filter(&dims, dim_json.as_deref())?;
            let attribute_filter = build_dimension_filter(&attrs, attr_json.as_deref())?;
            let facet_filter = build_dimension_filter(&facets, facet_json.as_deref())?;
            let filter = QueryFilter {
                indicator_id: indicator,
                indicator_prefix: prefix,
                search_q: q,
                ref_area_code: area,
                ref_area_tier: parsed_tier,
                time_period: period,
                period_from,
                period_to,
                collector_entity_id: collector,
                activity_id: activity,
                run_id,
                obs_status: status,
                dimension_filter,
                attribute_filter,
                facet_filter,
                as_of,
                include_history,
                exclude_flagged,
                quality_flag: flag,
                cursor,
                limit,
                with_context: !no_context,
                with_quality: !no_quality,
            };
            let res = data_cmds::run_query_with_pagination(
                remote.as_ref(),
                &eff.raw_database_url,
                filter,
                all_pages,
                max_pages,
            )
            .await?;
            data_cmds::emit_query_format(&res, &format, json_mode)?;
        }

        Commands::Indicators { action } => match action {
            IndicatorsCommands::List {
                q,
                prefix,
                area,
                tier,
                collector,
                unit,
                with_stats,
                limit,
                cursor,
            } => {
                let parsed_tier = match tier {
                    Some(t) => Some(GovernanceTier::parse(&t)?),
                    None => None,
                };
                let filter = IndicatorListFilter {
                    q,
                    prefix,
                    area,
                    tier: parsed_tier,
                    collector,
                    unit,
                    include_stats: with_stats,
                    limit,
                    cursor,
                };
                let res = match &remote {
                    Some(client) => client.list_indicators(&filter).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.list_indicators(&filter).await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_indicators_human)?;
            }
            IndicatorsCommands::Show {
                indicator_id,
                with_sample,
            } => {
                let res = match &remote {
                    Some(client) => client.show_indicator(&indicator_id, with_sample).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.get_indicator_detail(&indicator_id, with_sample).await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_indicator_detail_human)?;
            }
        },

        Commands::Documents { action } => match action {
            DocumentsCommands::List {
                q,
                doc_type,
                tier,
                area,
                collector,
                limit,
                cursor,
            } => {
                let parsed_tier = match tier {
                    Some(t) => Some(GovernanceTier::parse(&t)?),
                    None => None,
                };
                let filter = DocumentListFilter {
                    q,
                    doc_type,
                    tier: parsed_tier,
                    area,
                    collector,
                    limit,
                    cursor,
                };
                let res = match &remote {
                    Some(client) => client.list_documents(&filter).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.list_documents(&filter).await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_documents_human)?;
            }
            DocumentsCommands::Show {
                doc_id,
                with_chunks,
                chunk_limit,
                chunk_cursor,
            } => {
                let res = match &remote {
                    Some(client) => {
                        client
                            .show_document(&doc_id, with_chunks, chunk_limit, chunk_cursor.as_deref())
                            .await?
                    }
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store
                            .get_document_detail(&doc_id, with_chunks, chunk_limit, chunk_cursor.as_deref())
                            .await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_document_detail_human)?;
            }
        },

        Commands::Codelists {
            codelist,
            q,
            limit,
            cursor,
        } => {
            let res = match &remote {
                Some(client) => {
                    client
                        .list_codelists(codelist.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .list_codelists(codelist.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
            };
            emit_output(&res, json_mode, data_cmds::print_codelists_human)?;
        }

        Commands::Activities {
            tier,
            collector,
            q,
            limit,
            cursor,
        } => {
            let parsed_tier = match tier {
                Some(t) => Some(GovernanceTier::parse(&t)?),
                None => None,
            };
            let res = match &remote {
                Some(client) => {
                    client
                        .list_activities(parsed_tier, collector.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .list_activities(parsed_tier, collector.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
            };
            emit_output(&res, json_mode, data_cmds::print_activities_human)?;
        }

        Commands::Actors {
            tier,
            role,
            q,
            limit,
            cursor,
        } => {
            let parsed_tier = match tier {
                Some(t) => Some(GovernanceTier::parse(&t)?),
                None => None,
            };
            let res = match &remote {
                Some(client) => {
                    client
                        .list_actors(parsed_tier, role.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .list_actors(parsed_tier, role.as_deref(), q.as_deref(), limit, cursor.as_deref())
                        .await?
                }
            };
            emit_output(&res, json_mode, data_cmds::print_actors_human)?;
        }

        Commands::Runs {
            status,
            collector,
            activity,
            limit,
            cursor,
        } => {
            let res = match &remote {
                Some(client) => {
                    client
                        .list_runs(status.as_deref(), collector.as_deref(), activity.as_deref(), limit, cursor.as_deref())
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .list_runs(status.as_deref(), collector.as_deref(), activity.as_deref(), limit, cursor.as_deref())
                        .await?
                }
            };
            emit_output(&res, json_mode, data_cmds::print_runs_human)?;
        }

        Commands::Artifacts { action } => match action {
            ArtifactsCommands::List {
                activity,
                collector,
                format,
                limit,
                cursor,
            } => {
                let res = match &remote {
                    Some(client) => {
                        client
                            .list_artifacts(activity.as_deref(), collector.as_deref(), format.as_deref(), limit, cursor.as_deref())
                            .await?
                    }
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store
                            .list_artifacts(activity.as_deref(), collector.as_deref(), format.as_deref(), limit, cursor.as_deref())
                            .await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_artifacts_human)?;
            }
            ArtifactsCommands::Show { artifact_id } => {
                let res = match &remote {
                    Some(client) => client.show_artifact(&artifact_id).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.get_artifact_detail(&artifact_id).await?
                    }
                };
                emit_output(&res, json_mode, data_cmds::print_artifact_detail_human)?;
            }
        },

        Commands::Trace { obs_id } => {
            let trace = match &remote {
                Some(client) => client.trace_observation(&obs_id).await?,
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store.trace_observation(&obs_id).await?
                }
            };
            emit_output(&trace, json_mode, print_trace_human)?;
        }

        Commands::Quality { collector, epss } => {
            let report = match &remote {
                Some(client) => {
                    client
                        .quality_report(collector.as_deref(), epss.as_deref())
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .quality_report(collector.as_deref(), epss.as_deref())
                        .await?
                }
            };
            emit_output(&report, json_mode, print_quality_human)?;
        }

        Commands::Search { query, tier, limit } => {
            let parsed_tier = match tier {
                Some(t) => Some(GovernanceTier::parse(&t)?),
                None => None,
            };
            let res = match &remote {
                Some(client) => client.search_knowledge(&query, parsed_tier, limit).await?,
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store.search_knowledge(&query, parsed_tier, limit).await?
                }
            };
            emit_output(&res, json_mode, print_search_human)?;
        }

        Commands::Graph { action } => match action {
            GraphCommands::Query {
                node,
                relation,
                limit,
            } => {
                let res = match &remote {
                    Some(client) => {
                        client
                            .query_graph(node.as_deref(), relation.as_deref(), limit)
                            .await?
                    }
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store
                            .query_entity_graph(node.as_deref(), relation.as_deref(), limit)
                            .await?
                    }
                };
                emit_output(&res, json_mode, print_graph_human)?;
            }
            GraphCommands::Link {
                from,
                relation,
                to,
                weight,
                evidence,
                source_ref,
            } => {
                let (st, sid) = split_typed_node(&from, "--from")?;
                let (tt, tid) = split_typed_node(&to, "--to")?;
                let input = EntityLinkInput {
                    source_type: st,
                    source_id: sid,
                    relation_type: relation,
                    target_type: tt,
                    target_id: tid,
                    weight,
                    valid_from: None,
                    valid_to: None,
                    evidence_label: evidence,
                    source_ref: Some(source_ref),
                    metadata: json!({}),
                };
                let saved = match &remote {
                    Some(client) => client.create_graph_link(&input).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.upsert_entity_link(&input).await?
                    }
                };
                if json_mode {
                    println!("{}", serde_json::to_string_pretty(&saved)?);
                } else {
                    println!(
                        "Tautan tersimpan: {}:{} --[{}]--> {}:{} ({})",
                        saved.source_type,
                        saved.source_id,
                        saved.relation_type,
                        saved.target_type,
                        saved.target_id,
                        saved.link_id
                    );
                }
            }
        },

        Commands::Geo { action } => match action {
            GeoCommands::List {
                parent,
                tier,
                limit,
            } => {
                let parsed_tier = match tier {
                    Some(t) => Some(GovernanceTier::parse(&t)?),
                    None => None,
                };
                let units = match &remote {
                    Some(client) => {
                        client
                            .list_geo_units(parent.as_deref(), parsed_tier, limit)
                            .await?
                    }
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store
                            .list_geo_units(parent.as_deref(), parsed_tier, limit)
                            .await?
                    }
                };
                if json_mode {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "count": units.len(),
                            "geo_units": units,
                        }))?
                    );
                } else {
                    print_geo_human(&units);
                }
            }
            GeoCommands::Seed => {
                let store = CentralStore::connect(&eff.raw_database_url).await?;
                let count = store.seed_mempawah_geo_units(&repo_root).await?;
                if json_mode {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "ok": true,
                            "geo_units_seeded": count,
                            "source": "wilkerstat-2026_1",
                        }))?
                    );
                } else {
                    println!("Berhasil memuat {count} unit wilayah Mempawah (Wilkerstat 2026_1).");
                }
            }
        },

        Commands::Diversity { focus, with_db } => {
            let parsed_focus = DiversityFocus::parse(&focus);
            let want_db = with_db || matches!(parsed_focus, DiversityFocus::Db);
            let report = match &remote {
                Some(client) => client.diversity(parsed_focus, want_db).await?,
                None => {
                    let db_snap = if want_db {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        Some(store.database_diversity_snapshot().await?)
                    } else {
                        None
                    };
                    analyze_data_diversity(&repo_root, parsed_focus, db_snap)?
                }
            };
            emit_output(&report, json_mode, print_diversity_human)?;
        }

        Commands::Db { action } => match action {
            DbCommands::Health => {
                let report = match &remote {
                    Some(client) => client.db_health().await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.db_health_report().await?
                    }
                };
                emit_output(&report, json_mode, print_db_health_human)?;
            }
            DbCommands::Sanity { strict } => {
                let report = match &remote {
                    Some(client) => client.db_sanity().await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.db_sanity_check().await?
                    }
                };
                emit_output(&report, json_mode, print_db_sanity_human)?;
                if strict && report.checks_failed_critical > 0 {
                    return Err(SinError::PolicyBlocked(format!(
                        "{} sanity check kritis gagal (status={})",
                        report.checks_failed_critical, report.overall_status
                    )));
                }
            }
            DbCommands::Tables { limit } => {
                let report = match &remote {
                    Some(client) => client.db_tables(limit).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.db_tables_preview(limit).await?
                    }
                };
                emit_output(&report, json_mode, print_db_tables_human)?;
            }
        },

        Commands::Doctor { strict, fix } => {
            if fix {
                let fix_report = match &remote {
                    Some(client) => client.doctor_fix().await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.doctor_auto_fix(&repo_root).await?
                    }
                };
                emit_output(&fix_report, json_mode, print_doctor_fix_human)?;
                if strict && !fix_report.post_check.is_agent_ready {
                    return Err(SinError::PolicyBlocked(format!(
                        "sin doctor --fix selesai namun masih gagal strict gate: status={}, critical={}, warning={}",
                        fix_report.post_check.overall_status,
                        fix_report.post_check.summary.critical_failures,
                        fix_report.post_check.summary.warning_failures
                    )));
                }
            } else {
                let report = match &remote {
                    Some(client) => client.doctor().await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.agent_readiness_doctor(&repo_root).await?
                    }
                };
                emit_output(&report, json_mode, print_doctor_human)?;
                if strict && !report.is_agent_ready {
                    return Err(SinError::PolicyBlocked(format!(
                        "sin doctor --strict gagal: status={}, skor={:.1}%, critical={}, warning={}",
                        report.overall_status,
                        report.agent_readiness_score_pct,
                        report.summary.critical_failures,
                        report.summary.warning_failures
                    )));
                }
            }
        }

        Commands::Anomalies {
            flag,
            area,
            indicator,
            limit,
        } => {
            let report = match &remote {
                Some(client) => {
                    client
                        .anomaly_triage(
                            flag.as_deref(),
                            area.as_deref(),
                            indicator.as_deref(),
                            limit,
                        )
                        .await?
                }
                None => {
                    let store = CentralStore::connect(&eff.raw_database_url).await?;
                    store
                        .query_anomaly_triage(
                            flag.as_deref(),
                            area.as_deref(),
                            indicator.as_deref(),
                            limit,
                        )
                        .await?
                }
            };
            emit_output(&report, json_mode, print_anomalies_human)?;
        }

        Commands::Auth { action } => {
            auth_cmds::run_auth_command(action, &eff.raw_database_url, json_mode).await?;
        }

        Commands::Feedback { action } => match action {
            FeedbackCommands::List {
                slug,
                status,
                limit,
            } => {
                let filter = InsightFeedbackFilter {
                    slug,
                    status: Some(status),
                    limit: Some(limit),
                };
                let report = match &remote {
                    Some(client) => client.list_feedback(&filter).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.list_insight_feedback(&filter).await?
                    }
                };
                emit_output(&report, json_mode, print_feedback_list_human)?;
            }
            FeedbackCommands::Submit {
                slug,
                verdict,
                role,
                org,
                comment,
            } => {
                let input = InsightFeedbackInput {
                    article_slug: slug,
                    verdict,
                    reviewer_role: role,
                    reviewer_org: org,
                    comment,
                    surface: Some("cli".to_string()),
                    website_hp: None,
                };
                let saved = match &remote {
                    Some(client) => client.submit_feedback(&input).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.record_insight_feedback(&input).await?
                    }
                };
                emit_output(&saved, json_mode, print_feedback_record_human)?;
            }
            FeedbackCommands::Resolve {
                feedback_id,
                status,
                note,
            } => {
                let input = InsightFeedbackResolveInput {
                    status: Some(status),
                    resolution_note: note,
                };
                let updated = match &remote {
                    Some(client) => client.resolve_feedback(&feedback_id, &input).await?,
                    None => {
                        let store = CentralStore::connect(&eff.raw_database_url).await?;
                        store.resolve_insight_feedback(&feedback_id, &input).await?
                    }
                };
                emit_output(&updated, json_mode, print_feedback_record_human)?;
            }
        },

        Commands::Schema { target } => {
            let schema: Value = match target.to_ascii_lowercase().as_str() {
                "todo" => serde_json::to_value(schema_for!(TodoReport))?,
                "calendar" => serde_json::to_value(schema_for!(CalendarReport))?,
                "timeline" => serde_json::to_value(schema_for!(TimelineReport))?,
                "ingest" => serde_json::to_value(schema_for!(IngestReport))?,
                "query" => serde_json::to_value(schema_for!(QueryResult))?,
                "trace" => serde_json::to_value(schema_for!(ProvenanceTrace))?,
                "quality" => serde_json::to_value(schema_for!(QualityReport))?,
                "diversity" => serde_json::to_value(schema_for!(DiversityReport))?,
                "doctor" => serde_json::to_value(schema_for!(DoctorReport))?,
                "doctor-fix" => serde_json::to_value(schema_for!(DoctorFixReport))?,
                "anomalies" => serde_json::to_value(schema_for!(AnomalyTriageReport))?,
                "db" | "db-sanity" => serde_json::to_value(schema_for!(DbSanityReport))?,
                "db-health" => serde_json::to_value(schema_for!(DbHealthReport))?,
                "db-tables" => serde_json::to_value(schema_for!(DbTablesPreviewReport))?,
                "sources" | "sources-freshness" => {
                    serde_json::to_value(schema_for!(SourcesFreshnessReport))?
                }
                "sources-check" => serde_json::to_value(schema_for!(SourcesCheckReport))?,
                "sources-completeness" => {
                    serde_json::to_value(schema_for!(SourcesCompletenessReport))?
                }
                "search" => serde_json::to_value(schema_for!(SearchResult))?,
                "graph" => serde_json::to_value(schema_for!(GraphQueryResult))?,
                "geo" => serde_json::to_value(schema_for!(GeoUnitRecord))?,
                "indicators" => serde_json::to_value(schema_for!(IndicatorListResponse))?,
                "indicator-detail" => serde_json::to_value(schema_for!(IndicatorDetailResponse))?,
                "documents" => serde_json::to_value(schema_for!(DocumentListResponse))?,
                "document-detail" => serde_json::to_value(schema_for!(DocumentDetailResponse))?,
                "codelists" => serde_json::to_value(schema_for!(CodelistListResponse))?,
                "activities" => serde_json::to_value(schema_for!(ActivityListResponse))?,
                "actors" => serde_json::to_value(schema_for!(ActorListResponse))?,
                "runs" => serde_json::to_value(schema_for!(IngestionRunListResponse))?,
                "artifacts" => serde_json::to_value(schema_for!(ArtifactListResponse))?,
                "artifact-detail" => serde_json::to_value(schema_for!(RawArtifactRecord))?,
                other => {
                    return Err(SinError::Validation(format!(
                        "schema `{other}` tidak dikenal (pilih: todo, ingest, query, trace, quality, diversity, doctor, doctor-fix, db, sources, search, graph, geo, indicators, indicator-detail, documents, document-detail, codelists, activities, actors, runs, artifacts, artifact-detail)"
                    )));
                }
            };
            println!("{}", serde_json::to_string_pretty(&schema)?);
        }
    }

    Ok(())
}

async fn handle_config(
    cfg_path: &Path,
    action: ConfigCommands,
    global_base_url: Option<&str>,
    global_api_key: Option<&str>,
    global_database_url: Option<&str>,
    force_local: bool,
    json_mode: bool,
) -> SinResult<()> {
    match action {
        ConfigCommands::Set {
            set_base_url,
            set_api_key,
            api_key_stdin,
            set_database_url,
        } => {
            let mut stored = load_stored_config(cfg_path)?;
            let mut updated = Vec::new();

            if let Some(url) = set_base_url.as_deref().or(global_base_url) {
                stored.base_url = Some(normalize_base_url(url)?);
                updated.push("base_url");
            }
            if api_key_stdin {
                stored.api_key = Some(read_secret_from_stdin()?);
                updated.push("api_key");
            } else if let Some(key) = set_api_key.as_deref().or(global_api_key) {
                let trimmed = key.trim();
                if trimmed.is_empty() {
                    return Err(SinError::Validation("`api_key` tidak boleh kosong".into()));
                }
                stored.api_key = Some(trimmed.to_string());
                updated.push("api_key");
            }
            if let Some(db) = set_database_url.as_deref().or(global_database_url) {
                stored.database_url = Some(normalize_database_url_opt(db)?);
                updated.push("database_url");
            }

            if updated.is_empty() {
                return Err(SinError::Validation(
                    "tentukan minimal satu nilai: `--base-url <URL>`, `--api-key <KEY>` (atau `--api-key-stdin`), atau `--database-url <URL>`".into(),
                ));
            }

            save_stored_config(cfg_path, &stored)?;
            let eff = resolve_effective_config(cfg_path, None, None, None, false)?;
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": true,
                        "updated_fields": updated,
                        "config": eff,
                    }))?
                );
            } else {
                println!(
                    "Konfigurasi tersimpan di {} (izin 0600). Diperbarui: {}",
                    cfg_path.display(),
                    updated.join(", ")
                );
                print_config_human(&eff);
            }
        }

        ConfigCommands::Show => {
            let eff = resolve_effective_config(
                cfg_path,
                global_base_url,
                global_api_key,
                global_database_url,
                force_local,
            )?;
            emit_output(&eff, json_mode, print_config_human)?;
        }

        ConfigCommands::Unset {
            clear_base_url,
            clear_api_key,
            clear_database_url,
            all,
        } => {
            let mut stored = load_stored_config(cfg_path)?;
            let mut cleared = Vec::new();
            if all {
                stored = StoredConfig::default();
                cleared.extend(["base_url", "api_key", "database_url"]);
            } else {
                if clear_base_url {
                    stored.base_url = None;
                    cleared.push("base_url");
                }
                if clear_api_key {
                    stored.api_key = None;
                    cleared.push("api_key");
                }
                if clear_database_url {
                    stored.database_url = None;
                    cleared.push("database_url");
                }
            }
            if cleared.is_empty() {
                return Err(SinError::Validation(
                    "pilih minimal satu: `--clear-base-url`, `--clear-api-key`, `--clear-database-url`, atau `--all`".into(),
                ));
            }
            save_stored_config(cfg_path, &stored)?;
            let eff = resolve_effective_config(cfg_path, None, None, None, false)?;
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "ok": true,
                        "cleared_fields": cleared,
                        "config": eff,
                    }))?
                );
            } else {
                println!("Konfigurasi dihapus: {}", cleared.join(", "));
                print_config_human(&eff);
            }
        }

        ConfigCommands::Ping => {
            let eff = resolve_effective_config(
                cfg_path,
                global_base_url,
                global_api_key,
                global_database_url,
                false,
            )?;
            let Some(url) = eff.base_url.as_deref() else {
                return Err(SinError::Validation(
                    "`base_url` belum disetel; jalankan `sin config set --base-url https://... --api-key ...` terlebih dahulu".into(),
                ));
            };
            let client = RemoteClient::new(url, eff.raw_api_key.as_deref())?;
            let result = client.ping().await?;
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                println!(
                    "OK: terhubung ke {} (auth_required={}, auth_status={})",
                    result["base_url"].as_str().unwrap_or(url),
                    result["auth_required"].as_bool().unwrap_or(false),
                    result["auth_status"].as_str().unwrap_or("-")
                );
            }
        }
    }
    Ok(())
}

fn emit_output<T: serde::Serialize>(
    value: &T,
    json_mode: bool,
    human_fn: fn(&T),
) -> SinResult<()> {
    if json_mode {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        human_fn(value);
    }
    Ok(())
}

fn parse_format(raw: &str) -> SinResult<SourceFormat> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "csv" | "tsv" => Ok(SourceFormat::Csv),
        "excel" | "xlsx" | "xls" | "ods" => Ok(SourceFormat::Excel),
        "pdf" => Ok(SourceFormat::Pdf),
        "md" | "txt" | "text" | "text_doc" => Ok(SourceFormat::TextDoc),
        "api" | "api_json" | "json" => Ok(SourceFormat::ApiJson),
        "sdmx" => Ok(SourceFormat::Sdmx),
        "geojson" => Ok(SourceFormat::GeoJson),
        other => Err(SinError::Validation(format!(
            "format `{other}` tidak dikenal (pilih: csv, excel, pdf, md/txt, api_json, sdmx, geojson)"
        ))),
    }
}

fn resolve_repo_root(explicit: Option<&Path>) -> SinResult<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    let cwd = std::env::current_dir()?;
    for candidate in cwd.ancestors() {
        if candidate.join("docs/roadmap/roadmap.json").is_file() {
            return Ok(candidate.to_path_buf());
        }
    }
    Ok(cwd)
}

fn print_config_human(c: &EffectiveConfig) {
    println!("Konfigurasi CLI `sin` ({})", c.config_path);
    println!("  Mode aktif   : {}", c.mode);
    println!(
        "  Base URL     : {} (sumber: {})",
        c.base_url.as_deref().unwrap_or("<belum diset>"),
        c.base_url_source
    );
    println!(
        "  API Key      : {} (sumber: {})",
        c.api_key_masked.as_deref().unwrap_or("<belum diset>"),
        c.api_key_source
    );
    println!(
        "  Database URL : {} (sumber: {})",
        c.database_url_masked, c.database_url_source
    );
}

fn print_todo_human(r: &TodoReport) {
    println!(
        "Roadmap To-Do ({} cocok | siap: human_only={}, agent_only={}, hybrid={})",
        r.matched_count,
        r.ready_counts.get("human_only").copied().unwrap_or(0),
        r.ready_counts.get("agent_only").copied().unwrap_or(0),
        r.ready_counts.get("hybrid").copied().unwrap_or(0),
    );
    for item in &r.items {
        let ready_mark = if item.is_ready { "SIAP" } else { "BLOK" };
        println!(
            "- [{}] {} ({:?} | {}) — {}",
            ready_mark, item.id, item.executor, item.priority_tier, item.title
        );
    }
}

fn print_ingest_human(r: &IngestReport) {
    println!(
        "Ingest [{}] format={} collector={} tier={} parsed={} (baru={}, revisi={}, tetap={}, ditolak={}) docs={} chunks={} sha256={}",
        if r.dry_run { "DRY-RUN" } else { "TERSIMPAN" },
        r.source_format,
        r.collector_entity_id,
        r.tier,
        r.observations_parsed,
        r.observations_inserted,
        r.observations_revised,
        r.observations_unchanged,
        r.observations_rejected,
        r.documents_stored,
        r.chunks_stored,
        &r.sha256[..12.min(r.sha256.len())]
    );
}

fn print_search_human(r: &SearchResult) {
    println!("Hasil Pencarian `{}`: {} temuan", r.query, r.count);
    for h in &r.hits {
        println!(
            "- [{} | skor={:.3}] {} — {} ({})",
            h.hit_type, h.rank, h.title, h.snippet, h.source_ref
        );
    }
}

fn print_graph_human(r: &GraphQueryResult) {
    println!("Graf Relasi ({} tautan):", r.count);
    for l in &r.links {
        println!(
            "- {}:{} --[{}]--> {}:{} [{}]",
            l.source_type, l.source_id, l.relation_type, l.target_type, l.target_id, l.evidence_label
        );
    }
}

fn print_geo_human(units: &[GeoUnitRecord]) {
    println!("Unit Wilayah Temporal ({} entri):", units.len());
    for g in units.iter().take(40) {
        println!(
            "- {} [bps={} | tier={} | parent={}] {}",
            g.geo_id,
            g.bps_code,
            g.tier,
            g.parent_geo_id.as_deref().unwrap_or("-"),
            g.name
        );
    }
}

fn split_typed_node(raw: &str, flag: &str) -> SinResult<(String, String)> {
    let Some((t, id)) = raw.split_once(':') else {
        return Err(SinError::Validation(format!(
            "`{flag}` harus berformat `type:id` (contoh: `indicator:bps.tpt` atau `geo:geo-6104`), diterima: `{raw}`"
        )));
    };
    let t = t.trim();
    let id = id.trim();
    if t.is_empty() || id.is_empty() {
        return Err(SinError::Validation(format!(
            "`{flag}` tipe dan id tidak boleh kosong: `{raw}`"
        )));
    }
    Ok((t.to_string(), id.to_string()))
}

fn print_trace_human(t: &ProvenanceTrace) {
    println!("Provenance Trace untuk {}", t.observation.obs_id);
    println!(
        "  Indikator : {} ({}) = {:?} {} [{} / {}]",
        t.observation.indicator_id,
        t.observation.indicator_name,
        t.observation.obs_value,
        t.observation.unit,
        t.observation.ref_area_code,
        t.observation.time_period
    );
    println!(
        "  Pengumpul : {} ({} | tier={})",
        t.collector_display_name, t.collector_entity_id, t.collector_tier
    );
    println!("  Kegiatan  : {}", t.activity_name);
    println!(
        "  Artefak   : {} ({}, {} byte, sha256={})",
        t.raw_artifact.source_uri,
        t.raw_artifact.source_format,
        t.raw_artifact.byte_size,
        t.raw_artifact.sha256
    );
    println!(
        "  Ingest Run: {} ({}, status={})",
        t.ingestion_run.run_id, t.ingestion_run.ingestor_name, t.ingestion_run.status
    );
    println!("  Validasi  : {} aturan terekam", t.validation_checks.len());
}

fn print_quality_human(q: &QualityReport) {
    println!(
        "Quality Monitor: {} run | {} observasi | {}/{} cek lulus ({:.1}%)",
        q.total_runs,
        q.total_observations,
        q.passed_checks,
        q.total_checks,
        q.overall_pass_rate * 100.0
    );
    for ep in &q.by_epss_indicator {
        println!(
            "- EPSS {}: {}/{} lulus ({:.1}%, gagal={} dari {} baris)",
            ep.epss_indicator_code,
            ep.checks_passed,
            ep.checks_total,
            ep.pass_rate * 100.0,
            ep.rows_failed,
            ep.rows_checked
        );
    }
}

fn progress_bar(pct: f64, width: usize) -> String {
    let filled = ((pct / 100.0) * width as f64).round().clamp(0.0, width as f64) as usize;
    format!("{}{}", "#".repeat(filled), "-".repeat(width - filled))
}

fn print_diversity_human(r: &DiversityReport) {
    println!(
        "=== AUDIT KERAGAMAN DATA & CELAH BELUM MAKSIMAL (focus={}, skor kesiapan={:.1}%) ===",
        r.focus, r.overall_readiness_pct
    );
    println!();
    println!("1. Ringkasan Cakupan per Dimensi:");
    for d in &r.dimensions {
        println!(
            "  [{}] {:>5.1}% ({:>4}/{:<4}) | {:<43} | {}",
            progress_bar(d.coverage_pct, 12),
            d.coverage_pct,
            d.covered,
            d.total,
            d.label,
            d.highlight
        );
    }

    println!();
    println!(
        "2. Prioritas Apa yang Belum Maksimal ({} temuan):",
        r.underutilized_gaps.len()
    );
    for g in &r.underutilized_gaps {
        println!(
            "  [{}] {} — {}",
            g.severity.to_ascii_uppercase(),
            g.gap_id,
            g.title
        );
        println!("      Detail : {}", g.detail);
        println!("      Aksi   : {} [{}]", g.recommended_action, g.roadmap_refs.join(", "));
    }

    if let Some(dssd) = &r.dssd {
        if !dssd.lowest_coverage_urusan.is_empty() {
            println!();
            println!("3. Urusan DSSD SIPD dengan Keterisian Terendah:");
            for u in dssd.lowest_coverage_urusan.iter().take(6) {
                println!(
                    "  - {:<5} {:>5.1}% ({:>3}/{:<3}) {}",
                    u.urusan_code, u.fill_pct, u.filled, u.total, u.urusan_name
                );
            }
        }
    }

    if let Some(db) = &r.database {
        println!();
        println!(
            "4. Status PostgreSQL 16 Live: {} obs aktif | {} dokumen FTS ({} chunk) | {} geo | {} graf | {} konteks",
            db.total_observations_current,
            db.total_knowledge_documents,
            db.total_document_chunks,
            db.total_geo_units,
            db.total_entity_links,
            db.total_expert_contexts
        );
        if !db.tiers_with_zero_observations.is_empty() {
            println!(
                "   Tingkatan 0 observasi: {}",
                db.tiers_with_zero_observations.join(", ")
            );
        }
    }
}

fn print_db_health_human(h: &DbHealthReport) {
    println!(
        "=== KESEHATAN DATABASE PERSISTEN POSTGRESQL 16 (status={}) ===",
        h.status.to_ascii_uppercase()
    );
    println!(
        "  Database : {} | Ukuran: {:.2} MB | Ping: {:.2} ms | Koneksi aktif: {}",
        h.database_name, h.database_size_mb, h.ping_latency_ms, h.active_connections
    );
    println!(
        "  Skema    : {}/{} tabel v2 hadir | {}/{} indeks krusial (GIN/bitemporal/FTS) valid",
        h.tables_present,
        h.tables_expected,
        h.required_indexes_present,
        h.required_indexes_expected
    );
    if !h.missing_tables.is_empty() {
        println!("  Tabel hilang : {}", h.missing_tables.join(", "));
    }
    if !h.missing_or_invalid_indexes.is_empty() {
        println!(
            "  Indeks hilang: {}",
            h.missing_or_invalid_indexes.join(", ")
        );
    }
    println!();
    println!("  Ringkasan {} Tabel:", h.tables.len());
    for t in &h.tables {
        let mark = if t.present { "OK" } else { "MISSING" };
        println!(
            "    [{:<7}] {:<24} {:>6} baris | {}",
            mark, t.table_name, t.row_count, t.role
        );
    }
}

fn print_db_sanity_human(s: &DbSanityReport) {
    println!(
        "=== SANITY CHECK DATABASE PERSISTEN ({}) ===",
        s.overall_status.to_ascii_uppercase()
    );
    println!(
        "  Lulus: {}/{} | Gagal kritis: {} | Peringatan: {} | NO DUMMY: {} | Privasi EA-02: {} | Portabel: {}",
        s.checks_passed,
        s.checks_total,
        s.checks_failed_critical,
        s.checks_failed_warning,
        s.no_dummy_verified,
        s.privacy_clean,
        s.portable_clean
    );
    println!();
    for c in &s.checks {
        let badge = if c.passed {
            "PASS"
        } else if c.severity == "kritis" {
            "FAIL"
        } else {
            "WARN"
        };
        println!(
            "  [{}] {} ({:<11}) — {} (pelanggaran={})",
            badge, c.check_id, c.category, c.summary, c.violations
        );
    }
    println!();
    println!("  Status Tabel Interaksi Manusia (Prinsip NO DUMMY):");
    for (tbl, msg) in &s.human_input_tables_status {
        println!("    - {:<20}: {}", tbl, msg);
    }
}

fn print_db_tables_human(rep: &DbTablesPreviewReport) {
    println!(
        "=== PRATINJAU {} TABEL POSTGRESQL 16 (maks {} baris nyata/tabel) ===",
        rep.total_tables, rep.limit_per_table
    );
    for t in &rep.tables {
        println!();
        println!(
            "## {} ({} baris) — {}",
            t.table_name, t.row_count, t.role
        );
        println!("   Kolom: {}", t.columns.join(", "));
        if t.sample_rows.is_empty() {
            println!("   (0 baris — tidak diisi data dummy)");
        } else {
            for (i, row) in t.sample_rows.iter().enumerate() {
                let compact = serde_json::to_string(row).unwrap_or_default();
                let clipped: String = compact.chars().take(180).collect();
                println!("   [{}] {}{}", i + 1, clipped, if compact.len() > 180 { "..." } else { "" });
            }
        }
    }
}

fn print_sources_freshness_human(rep: &SourcesFreshnessReport) {
    println!(
        "=== STATUS WATERMARK LAST_UPDATE LINTAS SUMBER ({} sumber terekam) ===",
        rep.total_sources
    );
    for f in &rep.families {
        println!(
            "  - {:<18} | sumber={:>4} | updated={:>3} | unchanged={:>3} | pii_blocked={:>2} | err={:>2} | baris={:>6} | upstream_max={}",
            f.source_family,
            f.total_sources,
            f.updated_count,
            f.unchanged_count,
            f.skipped_pii_count,
            f.error_count,
            f.total_records,
            f.max_upstream_last_modified.as_deref().unwrap_or("-")
        );
    }
    if !rep.sources.is_empty() {
        println!();
        println!("  Contoh Watermark Terakhir (maks 15):");
        for s in rep.sources.iter().take(15) {
            println!(
                "    [{}] {:<34} | method={:<24} | upstream={} | baris={}",
                s.check_status,
                s.source_key,
                s.check_method,
                s.upstream_last_modified.as_deref().unwrap_or("-"),
                s.records_count
            );
        }
    }
}

fn print_sources_check_human(rep: &SourcesCheckReport) {
    println!(
        "=== PROBE LAST_UPDATE HULU ({}/{} keluarga perlu sinkronisasi) ===",
        rep.families_needing_update, rep.total_families_checked
    );
    for c in &rep.checks {
        let mark = match c.status.as_str() {
            "error" => "ERROR",
            "skipped_no_api_key" => "SKIP",
            _ if c.needs_ingest => "UPDATE",
            _ => "OK",
        };
        println!(
            "  [{:<6}] {:<18} | {:<36} | upstream={} | stored={} | delta={}/{}",
            mark,
            c.source_family,
            c.check_method,
            c.upstream_last_modified.as_deref().unwrap_or("-"),
            c.stored_last_modified.as_deref().unwrap_or("-"),
            c.items_needing_update,
            c.items_checked
        );
    }
    if !rep.next_actions.is_empty() {
        println!();
        println!("  Langkah Berikutnya:");
        for a in &rep.next_actions {
            println!("    - {a}");
        }
    }
}

fn print_sources_completeness_human(rep: &SourcesCompletenessReport) {
    println!(
        "=== AUDIT KELENGKAPAN SEMUA TAHUN & MEKANISME LAST_UPDATE ({:.1}%) ===",
        rep.overall_completeness_pct
    );
    println!(
        "  Observasi aktif : {} | Total watermark: {} | Semua sumber punya cek last_update: {}",
        rep.total_observations_current,
        rep.total_watermarks,
        rep.all_sources_have_last_update_check
    );
    if !rep.distinct_periods_global.is_empty() {
        println!(
            "  Rentang tahun   : {}..{} ({} tahun unik: {})",
            rep.distinct_periods_global.first().map(String::as_str).unwrap_or("-"),
            rep.distinct_periods_global.last().map(String::as_str).unwrap_or("-"),
            rep.distinct_periods_global.len(),
            rep.distinct_periods_global.join(", ")
        );
    }
    println!();
    for f in &rep.families {
        let lu_badge = if f.has_last_update_mechanism { "OK" } else { "MISSING" };
        println!(
            "  [{:<7}] {:<16} | {:>5.1}% ({}/{}) | thn={}..{} ({} thn) | obs={:>6} | err={} | pii_blk={}",
            lu_badge,
            f.source_family,
            f.coverage_pct,
            f.complete_sources,
            f.expected_sources,
            f.min_period.as_deref().unwrap_or("-"),
            f.max_period.as_deref().unwrap_or("-"),
            f.distinct_periods_count,
            f.observations_current,
            f.error_sources,
            f.pii_blocked_sources
        );
        println!(
            "           Kebijakan : {} | Mekanisme last_update: {} (upstream_max={})",
            f.all_years_policy,
            f.last_update_mechanism,
            f.latest_upstream_last_modified.as_deref().unwrap_or("-")
        );
    }
    if !rep.next_actions.is_empty() {
        println!();
        println!("  Rekomendasi Aksi:");
        for a in &rep.next_actions {
            println!("    - {a}");
        }
    }
}

fn print_doctor_human(rep: &DoctorReport) {
    println!(
        "SIN Deterministic Agent-Readiness Doctor — status={} | agent_ready={} | skor={:.1}%",
        rep.overall_status, rep.is_agent_ready, rep.agent_readiness_score_pct
    );
    println!(
        "  Ringkasan : {}/{} cek lulus (critical_fail={}, warning_fail={}, info={}) | obs_aktif={} | indikator={} | geo_units={} | kelengkapan={:.1}%",
        rep.summary.passed_checks,
        rep.summary.total_checks,
        rep.summary.critical_failures,
        rep.summary.warning_failures,
        rep.summary.info_notes,
        rep.summary.total_observations_current,
        rep.summary.total_indicators,
        rep.summary.total_geo_units,
        rep.summary.overall_completeness_pct
    );
    println!();
    for c in &rep.checks {
        let badge = if c.severity == "info" {
            "INFO"
        } else if c.passed {
            "PASS"
        } else if c.severity == "critical" {
            "FAIL"
        } else {
            "WARN"
        };
        let fix_tag = if !c.passed && c.auto_fixable {
            " [auto-fixable]"
        } else {
            ""
        };
        println!(
            "  [{badge:4}] {} ({}) — {}{fix_tag}",
            c.check_id, c.pillar, c.title
        );
        println!("         {}", c.detail);
    }
    if !rep.remediation_actions.is_empty() {
        println!();
        println!("  Tindakan Perbaikan:");
        for a in &rep.remediation_actions {
            println!("    - {a}");
        }
    }
}

fn print_doctor_fix_human(rep: &DoctorFixReport) {
    println!("SIN Doctor Auto-Fix ({})", rep.executed_at);
    for a in &rep.actions {
        println!(
            "  [{}] {} — {} (rows={})",
            a.status.to_ascii_uppercase(),
            a.action_id,
            a.description,
            a.rows_affected
        );
    }
    println!();
    print_doctor_human(&rep.post_check);
}

fn build_dimension_filter(dims: &[String], dim_json: Option<&str>) -> SinResult<Option<Value>> {
    let mut map = serde_json::Map::new();
    if let Some(raw) = dim_json
        && !raw.trim().is_empty()
    {
        let parsed: Value = serde_json::from_str(raw).map_err(|e| {
            SinError::Validation(format!("`--dim-json` harus berupa JSON valid: {e}"))
        })?;
        let obj = parsed.as_object().ok_or_else(|| {
            SinError::Validation(
                "`--dim-json` harus berupa objek JSON (contoh: '{\"komoditas\":\"Padi\"}')".into(),
            )
        })?;
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    }
    for pair in dims {
        let Some((k, v)) = pair.split_once('=') else {
            return Err(SinError::Validation(format!(
                "`--dim` harus berformat `key=value`, diterima: `{pair}`"
            )));
        };
        let key = k.trim();
        let val = v.trim();
        if key.is_empty() {
            return Err(SinError::Validation(
                "nama dimensi pada `--dim` tidak boleh kosong".into(),
            ));
        }
        map.insert(key.to_string(), Value::String(val.to_string()));
    }
    if map.is_empty() {
        Ok(None)
    } else {
        Ok(Some(Value::Object(map)))
    }
}

fn print_anomalies_human(rep: &AnomalyTriageReport) {
    println!(
        "Triage Anomali Sumber Data | Baris bertanda: {} ({} indikator)",
        rep.total_flagged_rows, rep.total_flagged_indicators
    );
    if !rep.by_flag.is_empty() {
        println!("\nRingkasan per Flag Kualitas:");
        for f in &rep.by_flag {
            println!("  - {:<42} {:>6} baris ({} indikator)", f.flag, f.rows, f.indicators);
        }
    }
    if !rep.rows.is_empty() {
        println!("\nSampel Baris Terdampak ({} ditampilkan):", rep.rows.len());
        for r in &rep.rows {
            let val = r
                .obs_value
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "-".into());
            println!(
                "  - [{} | {}] {} = {} {} | flags={}",
                r.ref_area_code,
                r.time_period,
                r.indicator_id,
                val,
                r.unit,
                r.flags.join(",")
            );
        }
    }
}

fn print_feedback_list_human(rep: &InsightFeedbackListResponse) {
    println!(
        "Masukan & Konfirmasi Manusia Portal Editorial | Total: {} (open={}, resolved={})",
        rep.count, rep.open_count, rep.resolved_count
    );
    if rep.items.is_empty() {
        println!("  (belum ada masukan pada filter ini)");
        return;
    }
    for item in &rep.items {
        let org = item
            .reviewer_org
            .as_deref()
            .map(|o| format!(" — {o}"))
            .unwrap_or_default();
        println!(
            "\n[{}] ({}) slug={} verdict={} | {}{} via {}",
            item.feedback_id,
            item.status,
            item.article_slug,
            item.verdict,
            item.reviewer_role,
            org,
            item.surface
        );
        println!("  Komentar: {}", item.comment);
        if let Some(note) = &item.resolution_note {
            println!("  Tindak lanjut: {note}");
        }
        println!("  Waktu: {}", item.created_at);
    }
}

fn print_feedback_record_human(rec: &InsightFeedbackRecord) {
    println!(
        "OK [{}] status={} slug={} verdict={} ({})",
        rec.feedback_id, rec.status, rec.article_slug, rec.verdict, rec.reviewer_role
    );
    println!("  Komentar: {}", rec.comment);
    if let Some(note) = &rec.resolution_note {
        println!("  Catatan tindak lanjut: {note}");
    }
}

fn print_calendar_human(report: &CalendarReport) {
    println!(
        "Kalender Tenggat Mempawah (terverifikasi {}, cocok {}/{}, perlu konfirmasi lokal: {})",
        report.last_verified,
        report.matched_count,
        report.total_events,
        report.needs_confirmation_count
    );
    for ev in &report.items {
        let conf = if ev.needs_local_confirmation {
            " [PERLU KONFIRMASI LOKAL]"
        } else {
            ""
        };
        println!(
            "\n[{}] {} — {}{}",
            ev.window_label, ev.schedule_label, ev.title, conf
        );
        println!(
            "  ID: {} | Peran: {} | Kepastian: {}",
            ev.id,
            ev.role_labels.join(", "),
            ev.verification_label
        );
        if !ev.legal_basis.is_empty() {
            println!("  Dasar hukum: {}", ev.legal_basis.join("; "));
        }
        if !ev.notes.is_empty() {
            println!("  Catatan: {}", ev.notes);
        }
    }
}

fn print_timeline_human(report: &TimelineReport) {
    println!(
        "Timeline Terpadu Mempawah (acuan {}, urut end_date ASC -> start_date ASC | {}/{} terjadwal)",
        report.as_of, report.scheduled_count, report.total_items
    );
    for it in &report.items {
        let range = match (&it.start_date, &it.end_date) {
            (Some(s), Some(e)) => format!("{s} -> {e}"),
            _ => "Belum ditetapkan / Terkunci Gerbang".to_string(),
        };
        let rem = it
            .days_remaining
            .map(|d| if d >= 0 { format!("H-{d}") } else { format!("H+{}", -d) })
            .unwrap_or_else(|| "Pending".to_string());
        println!(
            "\n[{} | {}] {} — {} ({})",
            range, rem, it.id, it.title, it.source_label
        );
        println!(
            "  Peran: {} | Label: {} | {}",
            it.role_labels.join(", "),
            it.labels.join(", "),
            it.date_certainty_label
        );
    }
}
