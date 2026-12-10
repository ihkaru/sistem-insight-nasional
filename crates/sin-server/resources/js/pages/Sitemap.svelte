<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import Globe from "lucide-svelte/icons/globe";
  import Building2 from "lucide-svelte/icons/building-2";
  import MapPin from "lucide-svelte/icons/map-pin";
  import Trees from "lucide-svelte/icons/trees";
  import ArrowUpRight from "lucide-svelte/icons/arrow-up-right";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";

  interface Props {
    total_articles: number;
    total_events: number;
    roadmap_done: number;
    roadmap_total: number;
    calm_models: number;
    welfare_series_count: number;
    welfare_gaps_count: number;
  }

  let {
    total_articles,
    total_events,
    roadmap_done,
    roadmap_total,
    calm_models,
    welfare_series_count,
    welfare_gaps_count,
  }: Props = $props();
</script>

<AppShell title="Peta Situs & Hierarki Wilayah · Sistem Insight Nasional" activePath="/peta-situs" wide={true}>
  <main class="container" style="max-width: 1200px">
    <section class="calm-hero" style="margin-bottom: 1.1rem">
      <span class="kicker">Arsitektur Informasi · Sistem Nasional dengan Wilayah Percontohan Daerah</span>
      <h1 style="margin: 0.25rem 0 0.4rem; font-size: 1.65rem">
        Peta Situs &amp; Hierarki Cakupan Wilayah (Nasional → Desa)
      </h1>
      <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
        Sistem Insight Nasional dirancang sebagai mesin analitik standar nasional yang dapat direplikasi lintas
        provinsi dan kabupaten/kota. Untuk memastikan akurasi lapangan, seluruh modul operasional saat ini diisi penuh
        pada wilayah percontohan <strong>Kabupaten Mempawah (61.02 / 6104)</strong> dengan pembanding Provinsi Kalimantan Barat.
      </p>
    </section>

    <section class="sitemap-tier-grid" aria-label="Empat Tingkat Hierarki Wilayah">
      <article class="sitemap-tier-card">
        <div class="sitemap-tier-head">
          <Globe size={18} />
          <Badge tone="ok">Standar Aktif</Badge>
        </div>
        <h2>1. Tingkat Nasional (Indonesia)</h2>
        <p>Kerangka hukum &amp; teknis Satu Data Indonesia, arsitektur FINOS CALM, pagar privasi UU PDP, serta standar IPEI &amp; Indeks Desa.</p>
        <div class="sitemap-tier-links">
          <Link href="/arsitektur">Arsitektur CALM ({calm_models} Model) <ArrowUpRight size={13} /></Link>
          <Link href="/peta-jalan">Peta Jalan Replikasi ({roadmap_done}/{roadmap_total}) <ArrowUpRight size={13} /></Link>
        </div>
      </article>

      <article class="sitemap-tier-card">
        <div class="sitemap-tier-head">
          <Building2 size={18} />
          <Badge tone="ok">Pembanding Aktif</Badge>
        </div>
        <h2>2. Prov. Kalimantan Barat (61)</h2>
        <p>Pembanding 14 kabupaten/kota: Indeks Desa 2025, UMK 2025, Debitur KUR/UMi, serta seri khusus provinsi (Inflasi IHK &amp; NTP).</p>
        <div class="sitemap-tier-links">
          <Link href="/kesejahteraan">Bandingkan di Kesejahteraan 5+1 <ArrowUpRight size={13} /></Link>
        </div>
      </article>

      <article class="sitemap-tier-card is-active">
        <div class="sitemap-tier-head">
          <MapPin size={18} />
          <Badge tone="warn">Wilayah Operasional Penuh</Badge>
        </div>
        <h2>3. Kab. Mempawah (61.02 / 6104)</h2>
        <p>Wilayah rintisan terisi penuh: 26 target RPJMD, 23 OPD Bank Oneda, {total_articles} bahan editorial, {welfare_series_count} seri kesejahteraan, &amp; paparan pimpinan.</p>
        <div class="sitemap-tier-links">
          <Link href="/?peran=semua">Beranda Peran Mempawah <ArrowUpRight size={13} /></Link>
          <Link href="/kesejahteraan">Dashboard 5+1 ({welfare_gaps_count} celah terbuka) <ArrowUpRight size={13} /></Link>
          <Link href="/insight/ringkasan-eksekutif-pimpinan?mode=paparan">Paparan Terpadu <ArrowUpRight size={13} /></Link>
        </div>
      </article>

      <article class="sitemap-tier-card">
        <div class="sitemap-tier-head">
          <Trees size={18} />
          <Badge tone="ok">67 Desa/Kel Terpetakan</Badge>
        </div>
        <h2>4. 9 Kecamatan &amp; 67 Desa/Kelurahan</h2>
        <p>Crosswalk 10-digit penuh, disparitas IDM 60 desa per kecamatan, profil spasial akar rumput, &amp; 4 Desa Cantik percontohan.</p>
        <div class="sitemap-tier-links">
          <Link href="/?peran=desa">Workspace Peran Desa <ArrowUpRight size={13} /></Link>
          <Link href="/timeline?sumber=calendar&tampilan=agenda&peran=desa">Jadwal RKP Desa <ArrowUpRight size={13} /></Link>
        </div>
      </article>
    </section>

    <section class="sitemap-dir-grid" aria-label="Direktori Lengkap Halaman dan API">
      <div class="welfare-panel">
        <h2 style="margin: 0 0 0.55rem; font-size: 1.05rem">A. Halaman Publik &amp; Analitik</h2>
        <ul class="sitemap-list">
          <li><Link href="/"><strong>/</strong> — Beranda Portal Berbasis Peran ({total_articles} bahan terkurasi)</Link></li>
          <li><Link href="/kualitas-pertumbuhan"><strong>/kualitas-pertumbuhan</strong> — Pemantau Kualitas Pertumbuhan Ekonomi (tersedia Mode Paparan via <code>?mode=paparan</code>)</Link></li>
          <li><Link href="/kesejahteraan"><strong>/kesejahteraan</strong> — Dashboard 5+1 Kesejahteraan Warga &amp; Peta Desil 1 (tersedia Mode Paparan via <code>?mode=paparan</code>)</Link></li>
          <li><Link href="/kebijakan"><strong>/kebijakan</strong> — 5 Resep Kebijakan Kesejahteraan (tersedia Mode Paparan 9 Slide)</Link></li>
          <li><Link href="/insight/ringkasan-eksekutif-pimpinan"><strong>/insight/&#123;slug&#125;</strong> — 22 Artikel Analitik (masing-masing mendukung <code>Mode Artikel ↔ Mode Paparan</code>)</Link></li>
          <li><Link href="/api-docs"><strong>/api-docs</strong> — Portal Dokumentasi OpenAPI 3.1 &amp; Registrasi Mandiri API Key</Link></li>
          <li><Link href="/peta-situs"><strong>/peta-situs</strong> — Peta Situs &amp; Hierarki Cakupan Nasional → Daerah</Link></li>
        </ul>
      </div>

      <div class="welfare-panel">
        <h2 style="margin: 0 0 0.55rem; font-size: 1.05rem">B. Jadwal, Tata Kelola, &amp; Operasi</h2>
        <ul class="sitemap-list">
          <li><Link href="/timeline"><strong>/timeline</strong> — Timeline &amp; Jadwal Terpadu (Kalender + Peta Jalan)</Link></li>
          <li><Link href="/timeline?sumber=calendar&tampilan=agenda"><strong>/timeline?sumber=calendar</strong> — Agenda Jadwal Resmi ({total_events} peristiwa · alias 301 dari <code>/kalender</code>)</Link></li>
          <li><Link href="/peta-jalan"><strong>/peta-jalan</strong> — Ruang Kendali Peta Jalan ({roadmap_done}/{roadmap_total} selesai)</Link></li>
          <li><Link href="/arsitektur"><strong>/arsitektur</strong> — Visualisasi Arsitektur FINOS CALM ({calm_models} model + SVG)</Link></li>
          <li><Link href="/tata-kelola"><strong>/tata-kelola</strong> — Governance-as-Code NIST OSCAL: 38 Indikator EPSS × UU 28/2026 × Gerbang Anggaran</Link></li>
        </ul>
      </div>

      <div class="welfare-panel">
        <h2 style="margin: 0 0 0.55rem; font-size: 1.05rem">C. Antarmuka JSON Terbuka (Agent-Ready API)</h2>
        <ul class="sitemap-list">
          <li><a href="/api/v1/openapi.json"><strong>GET /api/v1/openapi.json</strong> — Spesifikasi OpenAPI 3.1.0 seluruh endpoint publik &amp; data PostgreSQL</a></li>
          <li><a href="/api/v1/growth-quality"><strong>GET /api/v1/growth-quality</strong> — Kualitas Pertumbuhan Ekonomi (Indonesia &amp; Mempawah)</a></li>
          <li><a href="/api/v1/welfare"><strong>GET /api/v1/welfare</strong> — Data terstruktur Dashboard 5+1 &amp; 26 grafik visual</a></li>
          <li><a href="/api/v1/policy-brief"><strong>GET /api/v1/policy-brief</strong> — 5 resep kebijakan terstruktur &amp; 9 slide paparan</a></li>
          <li><a href="/api/v1/architecture"><strong>GET /api/v1/architecture</strong> — Katalog model, alur, kontrol, &amp; SVG CALM</a></li>
          <li><a href="/api/v1/calendar"><strong>GET /api/v1/calendar</strong> — Kalender tenggat resmi lintas peran</a></li>
          <li><a href="/api/v1/timeline"><strong>GET /api/v1/timeline</strong> — Gabungan jadwal kalender &amp; fase roadmap</a></li>
          <li><a href="/api/v1/taxonomy"><strong>GET /api/v1/taxonomy</strong> — Taksonomi resmi peran, status, &amp; kategori portal</a></li>
          <li><strong>GET /api/v1/indicators, /observations, /documents</strong> — Akses penuh seluruh data PostgreSQL dengan paginasi kursor (memerlukan API Key)</li>
        </ul>
      </div>

      <div class="welfare-panel">
        <h2 style="margin: 0 0 0.55rem; font-size: 1.05rem">D. Slot Replikasi Kabupaten/Kota Lain</h2>
        <p style="margin: 0; font-size: 0.86rem; color: var(--ink-secondary); line-height: 1.55">
          Seluruh komponen mesin analitik, validasi SDMX+/GSBPM, kontrol privasi UU PDP, dan Dashboard 5+1 dibangun
          terpisah dari data spesifik Mempawah. Kabupaten/kota mitra di luar Mempawah cukup menambahkan paket profil
          wilayah dan konektor BPS/CKAN/SIPD daerahnya agar langsung aktif di bawah hierarki nasional ini.
        </p>
      </div>
    </section>
  </main>
</AppShell>
