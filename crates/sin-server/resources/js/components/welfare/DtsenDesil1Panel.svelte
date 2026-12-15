<script lang="ts">
  import Briefcase from "lucide-svelte/icons/briefcase";
  import Layers from "lucide-svelte/icons/layers";
  import MapPin from "lucide-svelte/icons/map-pin";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Trophy from "lucide-svelte/icons/trophy";
  import Users from "lucide-svelte/icons/users";
  import Badge from "@/components/ui/Badge.svelte";
  import DtsenChoroplethMap from "@/components/welfare/DtsenChoroplethMap.svelte";
  import DtsenVillageExplorer from "@/components/welfare/DtsenVillageExplorer.svelte";
  import type { DtsenMempawahLive } from "@/lib/welfare-types";

  interface Props {
    dtsen: DtsenMempawahLive;
  }

  let { dtsen }: Props = $props();

  const fmtInt = (n: number): string => n.toLocaleString("id-ID");
  const topHighlights = $derived(dtsen.vulnerability_highlights.slice(0, 8));
  const livelihoods = $derived(dtsen.livelihood_highlights ?? []);
  const ladder = $derived(dtsen.convergence_ladder ?? []);
  const kalbarRank = $derived(dtsen.kalbar_ranking ?? []);
  const maxKalbarKk = $derived(Math.max(1, ...kalbarRank.map((r) => r.keluarga)));
  const kalbarSharePct = $derived(
    dtsen.total_keluarga_kalbar && dtsen.total_keluarga_kalbar > 0
      ? ((dtsen.total_keluarga_mempawah / dtsen.total_keluarga_kalbar) * 100)
          .toFixed(1)
          .replace(".", ",")
      : null
  );
  const desaSharePct = $derived(
    dtsen.penduduk_desa && dtsen.total_penduduk_mempawah > 0
      ? ((dtsen.penduduk_desa / dtsen.total_penduduk_mempawah) * 100)
          .toFixed(1)
          .replace(".", ",")
      : null
  );
</script>

<section class="dtsen-section" aria-label="Peta Keluarga Desil 1 DTSEN Mempawah">
  <div class="dtsen-head">
    <div>
      <span class="kicker">PostgreSQL Live · Kemenko Pemberdayaan Masyarakat · Auto-Sync Sensor Versi</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.22rem">
        Peta Keluarga Desil 1 (DTSEN) di {dtsen.villages_covered} Desa/Kelurahan Mempawah
      </h2>
      <p style="margin: 0; font-size: 0.87rem; color: var(--ink-muted)">
        Seluruh angka agregat publik (nol data pribadi/NIK) ditarik otomatis dari Dashboard DTSEN Versi {dtsen.versi_data} (pembaruan {dtsen.updated_date}) untuk menajamkan sasaran bantuan sosial, air minum, rumah layak huni, pendidikan, dan pemberdayaan ekonomi.
      </p>
    </div>
    <div class="dtsen-badges">
      <Badge tone="ok"><Users size={12} /> <span>{fmtInt(dtsen.total_keluarga_mempawah)} KK · {fmtInt(dtsen.total_penduduk_mempawah)} Jiwa</span></Badge>
      <Badge tone="neutral"><MapPin size={12} /> <span>{dtsen.villages_covered} Desa/Kel</span></Badge>
      {#if dtsen.mempawah_kalbar_rank}
        <Badge tone="neutral"><Trophy size={12} /> <span>#{dtsen.mempawah_kalbar_rank}/{kalbarRank.length} Kalbar</span></Badge>
      {/if}
      <Badge tone="warn"><span>Cut-off {dtsen.updated_date}</span></Badge>
    </div>
  </div>

  <details class="dtsen-update-note">
    <summary>
      <strong>Mengapa input desa/Dinsos di SIKS-NG tidak langsung mengubah angka DTSEN hari ini?</strong>
      <span class="dtsen-update-pill">Inpres 4/2025 · Siklus Triwulan</span>
    </summary>
    <p>
      Sesuai <strong>Inpres No. 4/2025</strong>, input SIKS-NG &amp; <em>ground check</em> pendamping PKH adalah tahap usulan lapangan. Setiap perubahan wajib melalui padupadan NIK SIAK <strong>Dukcapil</strong>, verifikasi <strong>Kemensos</strong>, lalu <strong>pemeringkatan ulang Desil 1–10 berkala per triwulan (3 bulan sekali) oleh BPS</strong>. Data yang tampil saat ini adalah rilis resmi <strong>Versi {dtsen.versi_data} (cut-off {dtsen.updated_date})</strong>; usulan setelah tanggal tersebut masuk antrean pemeringkatan triwulan berikutnya.
    </p>
  </details>

  <div class="dtsen-kpi-row">
    <article class="card dtsen-kpi">
      <span class="dtsen-kpi-lbl">Total Keluarga Desil 1</span>
      <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_keluarga_mempawah)} KK</strong>
      <span class="dtsen-kpi-sub">
        {fmtInt(dtsen.total_penduduk_mempawah)} penduduk
        {#if kalbarSharePct}· {kalbarSharePct}% dari Kalbar ({fmtInt(dtsen.total_keluarga_kalbar ?? 0)} KK){/if}
      </span>
    </article>
    <article class="card dtsen-kpi">
      <span class="dtsen-kpi-lbl">Lansia &amp; Disabilitas Desil 1</span>
      <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_lansia_mempawah)} Lansia</strong>
      <span class="dtsen-kpi-sub">{fmtInt(dtsen.total_disabilitas_mempawah)} penyandang disabilitas</span>
    </article>
    {#if dtsen.penduduk_desa && dtsen.penduduk_kelurahan}
      <article class="card dtsen-kpi">
        <span class="dtsen-kpi-lbl">Sebaran Desa vs Kelurahan</span>
        <strong class="dtsen-kpi-val">{desaSharePct}% di Desa</strong>
        <span class="dtsen-kpi-sub">
          {fmtInt(dtsen.penduduk_desa)} jiwa di desa · {fmtInt(dtsen.penduduk_kelurahan)} di kelurahan
        </span>
      </article>
    {/if}
    {#if dtsen.total_keluarga_nasional}
      <article class="card dtsen-kpi">
        <span class="dtsen-kpi-lbl">Acuan Nasional Desil 1</span>
        <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_keluarga_nasional)} KK</strong>
        <span class="dtsen-kpi-sub">DTSEN versi {dtsen.versi_data} ({dtsen.period})</span>
      </article>
    {/if}
  </div>

  {#if ladder.length > 0 || kalbarRank.length > 0}
    <div class="dtsen-two-col">
      {#if ladder.length > 0}
        <article class="card dtsen-panel">
          <div class="dtsen-subhead" style="margin-top: 0">
            <Layers size={15} /> <span>Tangga Penerimaan Program Bantuan (Konvergensi)</span>
          </div>
          <p class="dtsen-panel-sub">
            Pembagian seluruh {fmtInt(dtsen.total_keluarga_mempawah)} keluarga Desil 1 Mempawah menurut jumlah program bantuan yang diterima.
          </p>
          <div class="dtsen-bars">
            {#each ladder as tier (tier.id)}
              <div class="dtsen-bar-row">
                <div class="dtsen-bar-meta">
                  <span>{tier.label}</span>
                  <strong class="mono">{fmtInt(tier.keluarga)} KK ({tier.share_pct.toFixed(1).replace(".", ",")}%)</strong>
                </div>
                <div class="dtsen-track">
                  <div
                    class="dtsen-fill"
                    class:is-alert={tier.id === "prog-0"}
                    class:is-warn={tier.id === "prog-1"}
                    style={`width: ${Math.min(100, tier.share_pct)}%`}
                  ></div>
                </div>
              </div>
            {/each}
          </div>
          <p class="dtsen-src">
            Sumber: Kemenko PM — Dashboard DTSEN Desil 1 (Versi {dtsen.versi_data}, {dtsen.updated_date})
          </p>
        </article>
      {/if}

      {#if kalbarRank.length > 0}
        <article class="card dtsen-panel">
          <div class="dtsen-subhead" style="margin-top: 0">
            <Trophy size={15} /> <span>Perbandingan 14 Kab/Kota se-Kalbar (Keluarga Desil 1)</span>
          </div>
          <p class="dtsen-panel-sub">
            Kab. Mempawah berada di peringkat #{dtsen.mempawah_kalbar_rank ?? "-"} dari {kalbarRank.length} daerah — skala yang terukur untuk penuntasan cepat.
          </p>
          <div class="dtsen-bars is-compact">
            {#each kalbarRank as row (row.bps_code)}
              <div class="dtsen-bar-row" class:is-highlight={row.is_mempawah}>
                <div class="dtsen-bar-meta">
                  <span>#{row.rank} {row.nama_kabkot}</span>
                  <strong class="mono">{fmtInt(row.keluarga)} KK</strong>
                </div>
                <div class="dtsen-track">
                  <div
                    class="dtsen-fill"
                    class:is-alert={row.is_mempawah}
                    style={`width: ${Math.min(100, (row.keluarga / maxKalbarKk) * 100)}%`}
                  ></div>
                </div>
              </div>
            {/each}
          </div>
          <p class="dtsen-src">
            Sumber: Kemenko PM — Dashboard DTSEN Desil 1 Prov. Kalimantan Barat (Versi {dtsen.versi_data})
          </p>
        </article>
      {/if}
    </div>
  {/if}

  {#if topHighlights.length > 0}
    <div class="dtsen-subhead"><ShieldAlert size={15} /> <span>Celah Layanan Dasar, Bantuan, &amp; Pendidikan Desil 1 Mempawah</span></div>
    <div class="dtsen-grid">
      {#each topHighlights as item (item.id)}
        <article class="card dtsen-card">
          <div class="dtsen-card-top">
            <span class="dtsen-cat">{item.category}</span>
            {#if item.share_pct !== null}
              <Badge tone={item.share_pct >= 40 ? "warn" : "neutral"}>{item.share_pct.toFixed(1).replace(".", ",")}%</Badge>
            {/if}
          </div>
          <strong class="dtsen-card-val">{fmtInt(item.value)} {item.unit}</strong>
          <p class="dtsen-card-lbl">{item.label}</p>
        </article>
      {/each}
    </div>
  {/if}

  {#if livelihoods.length > 0}
    <div class="dtsen-subhead"><Briefcase size={15} /> <span>Profil Mata Pencaharian &amp; Potensi Pemberdayaan Ekonomi Desil 1</span></div>
    <div class="dtsen-grid">
      {#each livelihoods as item (item.id)}
        <article class="card dtsen-card">
          <div class="dtsen-card-top">
            <span class="dtsen-cat">{item.category}</span>
            {#if item.share_pct !== null}
              <Badge tone="neutral">{item.share_pct.toFixed(1).replace(".", ",")}%</Badge>
            {/if}
          </div>
          <strong class="dtsen-card-val">{fmtInt(item.value)} {item.unit}</strong>
          <p class="dtsen-card-lbl">{item.label}</p>
        </article>
      {/each}
    </div>
    <p class="dtsen-src">
      Sumber: Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (versi {dtsen.versi_data}, diperbarui {dtsen.updated_date}) · PostgreSQL Live
    </p>
  {/if}

  <DtsenChoroplethMap {dtsen} />
  <DtsenVillageExplorer {dtsen} />
</section>

<style>
  .dtsen-section { margin: 1.35rem 0 1.25rem; }
  .dtsen-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 0.85rem; flex-wrap: wrap; margin-bottom: 0.85rem; }
  .dtsen-badges { display: flex; gap: 0.45rem; flex-wrap: wrap; }
  .dtsen-kpi-row { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 210px), 1fr)); gap: 0.75rem; margin-bottom: 0.9rem; }
  .dtsen-kpi { padding: 0.85rem 1rem; display: flex; flex-direction: column; gap: 0.2rem; min-width: 0; }
  .dtsen-kpi-lbl { font-size: 0.76rem; font-weight: 700; color: var(--ink-muted); }
  .dtsen-kpi-val { font-size: 1.24rem; color: var(--ink-primary); }
  .dtsen-kpi-sub { font-size: 0.8rem; color: var(--ink-secondary); }
  .dtsen-two-col { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr)); gap: 0.9rem; margin: 0.9rem 0; }
  .dtsen-panel { padding: 0.95rem 1.05rem; display: flex; flex-direction: column; min-width: 0; }
  .dtsen-panel-sub { margin: 0 0 0.7rem; font-size: 0.82rem; color: var(--ink-muted); }
  .dtsen-bars { display: flex; flex-direction: column; gap: 0.55rem; }
  .dtsen-bars.is-compact { gap: 0.34rem; }
  .dtsen-bar-meta { display: flex; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap; font-size: 0.81rem; margin-bottom: 0.16rem; }
  .dtsen-bar-row.is-highlight .dtsen-bar-meta { color: var(--accent-clay); font-weight: 700; }
  .dtsen-track { height: 7px; border-radius: 999px; background: var(--bg-subtle); overflow: hidden; }
  .dtsen-fill { height: 100%; border-radius: 999px; background: var(--brand-teal); }
  .dtsen-fill.is-warn { background: var(--status-warn); }
  .dtsen-fill.is-alert { background: var(--accent-clay); }
  .dtsen-subhead { display: flex; align-items: center; gap: 0.45rem; font-size: 0.92rem; font-weight: 700; color: var(--ink-primary); margin: 0.9rem 0 0.55rem; }
  .dtsen-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 220px), 1fr)); gap: 0.7rem; }
  .dtsen-card { padding: 0.8rem 0.9rem; display: flex; flex-direction: column; gap: 0.25rem; min-width: 0; }
  .dtsen-card-top { display: flex; justify-content: space-between; align-items: center; gap: 0.4rem; flex-wrap: wrap; }
  .dtsen-cat { font-size: 0.72rem; font-weight: 700; color: var(--ink-muted); text-transform: uppercase; letter-spacing: 0.03em; }
  .dtsen-card-val { font-size: 1.08rem; color: var(--ink-primary); }
  .dtsen-card-lbl { margin: 0; font-size: 0.82rem; line-height: 1.38; color: var(--ink-secondary); }
  .dtsen-src { margin: 0.6rem 0 0; font-size: 0.74rem; color: var(--ink-muted); }
  .dtsen-update-note {
    margin: 0 0 0.85rem; padding: 0.6rem 0.85rem; border-radius: var(--radius-sm);
    border: 1px solid var(--border-rule); border-left: 3px solid var(--status-warn);
    background: var(--bg-clay-soft); font-size: 0.83rem; line-height: 1.48;
  }
  .dtsen-update-note summary {
    cursor: pointer; display: flex; align-items: center; justify-content: space-between;
    gap: 0.5rem; flex-wrap: wrap; color: var(--ink-primary);
  }
  .dtsen-update-note p { margin: 0.5rem 0 0; color: var(--ink-secondary); }
  .dtsen-update-pill {
    font-family: var(--font-mono); font-size: 0.72rem; font-weight: 700;
    color: var(--status-warn);
  }
  .mono { font-family: var(--font-mono); }
</style>
