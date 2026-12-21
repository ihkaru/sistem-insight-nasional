<script lang="ts">
  import Home from "lucide-svelte/icons/home";
  import MapPin from "lucide-svelte/icons/map-pin";
  import Search from "lucide-svelte/icons/search";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import type { DtsenMempawahLive } from "@/lib/welfare-types";

  interface Props {
    dtsen: DtsenMempawahLive;
  }

  let { dtsen }: Props = $props();

  let selectedKec = $state<string>("SEMUA");
  let prioFilter = $state<"semua" | "p12">("semua");
  let searchQuery = $state<string>("");
  let showAllRows = $state<boolean>(false);

  const fmtInt = (n: number): string => n.toLocaleString("id-ID");

  const villagePool = $derived(
    dtsen.all_villages && dtsen.all_villages.length > 0
      ? dtsen.all_villages
      : dtsen.priority_villages
  );

  const kecamatanOptions = $derived(
    Array.from(new Set(villagePool.map((v) => v.kecamatan).filter(Boolean))).sort()
  );

  const filteredVillages = $derived(
    villagePool.filter((v) => {
      if (selectedKec !== "SEMUA" && v.kecamatan !== selectedKec) return false;
      if (prioFilter === "p12" && !v.prioritas.includes("1") && !v.prioritas.includes("2")) {
        return false;
      }
      const q = searchQuery.trim().toLowerCase();
      if (q && !v.desa.toLowerCase().includes(q) && !v.kecamatan.toLowerCase().includes(q)) {
        return false;
      }
      return true;
    })
  );

  const displayedVillages = $derived(
    showAllRows || selectedKec !== "SEMUA" || searchQuery.trim().length > 0
      ? filteredVillages
      : filteredVillages.slice(0, 15)
  );
</script>

<div class="dtsen-exp-stack">
  {#if dtsen.kecamatan_rows.length > 0}
    <DataTableFigure
      title="Sebaran Desil 1 per Kecamatan (9 Kecamatan Mempawah)"
      subtitle="Urutan jumlah keluarga Desil 1 beserta keluarga yang belum menerima 1 pun program, rumah kurang layak huni (RTLH), dan keluarga tanpa air minum layak."
      scope="9 Kecamatan · Mempawah"
      caption="Sebaran keluarga, penduduk, belum terima program, RTLH, dan tanpa air minum layak Desil 1 per kecamatan di Kabupaten Mempawah"
      source={`Kemenko Pemberdayaan Masyarakat · Dashboard DTSEN Desil 1 (Versi ${dtsen.versi_data}, ${dtsen.updated_date})`}
    >
      {#snippet icon()}
        <MapPin size={17} />
      {/snippet}
      <thead>
        <tr>
          <th scope="col">Kecamatan</th>
          <th scope="col">Keluarga</th>
          <th scope="col">Penduduk</th>
          <th scope="col">0 Program</th>
          <th scope="col">RTLH</th>
          <th scope="col">Tanpa Air Minum</th>
        </tr>
      </thead>
      <tbody>
        {#each dtsen.kecamatan_rows as row (row.bps_code)}
          <tr>
            <td><strong>{row.kecamatan}</strong></td>
            <td class="mono">{fmtInt(row.keluarga)}</td>
            <td class="mono">{fmtInt(row.penduduk)}</td>
            <td class="mono">{fmtInt(row.belum_program)}</td>
            <td class="mono">{fmtInt(row.rtlh)}</td>
            <td class="mono">{fmtInt(row.tanpa_air_minum)}</td>
          </tr>
        {/each}
      </tbody>
    </DataTableFigure>
  {/if}

  {#if villagePool.length > 0}
    <div class="dtsen-filter-bar" role="region" aria-label="Filter Penjelajah 67 Desa DTSEN">
      <label class="dtsen-filter-item">
        <span>Kecamatan</span>
        <select bind:value={selectedKec} class="dtsen-select">
          <option value="SEMUA">Semua 9 Kecamatan ({villagePool.length} desa/kel)</option>
          {#each kecamatanOptions as k (k)}
            <option value={k}>{k}</option>
          {/each}
        </select>
      </label>
      <div class="dtsen-prio-btns">
        <button type="button" class="calm-tab" class:is-active={prioFilter === "semua"} onclick={() => (prioFilter = "semua")}>
          Semua Prioritas
        </button>
        <button type="button" class="calm-tab" class:is-active={prioFilter === "p12"} onclick={() => (prioFilter = "p12")}>
          Prioritas 1–2 Saja
        </button>
      </div>
      <label class="dtsen-search">
        <Search size={14} />
        <input type="search" placeholder="Cari nama desa/kelurahan..." bind:value={searchQuery} />
      </label>
    </div>

    <DataTableFigure
      title={`Penjelajah Desa/Kelurahan Desil 1 (${filteredVillages.length} dari ${villagePool.length} Desa/Kel)`}
      subtitle="Saring berdasarkan kecamatan, peringkat prioritas, atau nama desa untuk melihat celah bantuan pangan, 0-program, RTLH, usaha mikro, dan usia produktif tidak bekerja."
      scope={`Menampilkan ${displayedVillages.length} dari ${filteredVillages.length} Desa/Kel`}
      caption="Daftar lengkap desa dan kelurahan Desil 1 di Kabupaten Mempawah beserta celah layanan dan potensi usaha"
      source={`Kemenko Pemberdayaan Masyarakat · Dashboard DTSEN Desil 1 (Versi ${dtsen.versi_data}, ${dtsen.updated_date})`}
    >
      {#snippet icon()}
        <Home size={17} />
      {/snippet}
      <thead>
        <tr>
          <th scope="col">Desa / Kelurahan</th>
          <th scope="col">Kecamatan</th>
          <th scope="col">Prioritas</th>
          <th scope="col">Keluarga</th>
          <th scope="col">% dari KK</th>
          <th scope="col">0 Program</th>
          <th scope="col">RTLH</th>
          <th scope="col">Belum Pangan</th>
          <th scope="col">Punya Usaha</th>
          <th scope="col">Usia Prod. Nganggur</th>
        </tr>
      </thead>
      <tbody>
        {#if displayedVillages.length === 0}
          <tr>
            <td colspan="10" style="padding: 0.75rem">
              <EmptyState
                compact={true}
                title="Tidak ada desa/kelurahan yang cocok"
                description="Ubah kata kunci pencarian atau pilih ulang kecamatan/prioritas."
                actionLabel="Reset Filter"
                onAction={() => { selectedKec = "SEMUA"; prioFilter = "semua"; searchQuery = ""; }}
              />
            </td>
          </tr>
        {:else}
          {#each displayedVillages as v (v.bps_code)}
            <tr>
              <td><strong>{v.desa}</strong></td>
              <td>{v.kecamatan}</td>
              <td>
                <Badge tone={v.prioritas.includes("1") || v.prioritas.includes("2") ? "warn" : "neutral"}>
                  {v.prioritas}
                </Badge>
              </td>
              <td class="mono">{fmtInt(v.keluarga)}</td>
              <td class="mono">{v.desil1_rate_pct != null ? `${v.desil1_rate_pct.toFixed(1).replace(".", ",")}%` : "-"}</td>
              <td class="mono">{fmtInt(v.belum_program)}</td>
              <td class="mono">{fmtInt(v.rtlh)}</td>
              <td class="mono">{fmtInt(v.belum_pangan ?? 0)}</td>
              <td class="mono">{fmtInt(v.memiliki_usaha ?? 0)}</td>
              <td class="mono">{fmtInt(v.usia_produktif_nganggur ?? 0)}</td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </DataTableFigure>

    {#if filteredVillages.length > 15 && selectedKec === "SEMUA" && !searchQuery.trim()}
      <div style="display: flex; justify-content: center; margin-top: 0.5rem">
        <button type="button" class="btn btn-quiet btn-compact" onclick={() => (showAllRows = !showAllRows)}>
          {showAllRows ? "Ringkas ke 15 Desa Teratas" : `Tampilkan Seluruh ${filteredVillages.length} Desa/Kelurahan`}
        </button>
      </div>
    {/if}
  {/if}
</div>

<style>
  .dtsen-exp-stack { display: flex; flex-direction: column; gap: 1rem; margin-top: 1rem; }
  .dtsen-filter-bar {
    display: flex; flex-wrap: wrap; align-items: center; gap: 0.65rem;
    padding: 0.7rem 0.85rem; border-radius: 10px;
    background: var(--bg-subtle);
    border: 1px solid var(--border-rule);
  }
  .dtsen-filter-item { display: flex; align-items: center; gap: 0.45rem; font-size: 0.82rem; font-weight: 600; color: var(--ink-muted); max-width: 100%; }
  .dtsen-select {
    min-height: 44px; padding: 0.42rem 0.65rem; border-radius: var(--radius-sm); font-size: 0.84rem; max-width: 100%;
    border: 1px solid var(--border-control);
    background: var(--bg-sheet); color: var(--ink-primary);
  }
  .dtsen-prio-btns { display: flex; gap: 0.35rem; flex-wrap: wrap; }
  .dtsen-search {
    margin-left: auto; display: flex; align-items: center; gap: 0.4rem; flex: 1 1 200px; min-width: 0; max-width: 100%;
    min-height: 44px; padding: 0.36rem 0.65rem; border-radius: var(--radius-sm);
    border: 1px solid var(--border-control);
    background: var(--bg-sheet); color: var(--ink-muted);
  }
  .dtsen-search input { border: none; outline: none; background: transparent; font-size: 0.82rem; color: var(--ink-primary); min-width: 0; width: 100%; }
  .mono { font-family: var(--font-mono); }
</style>
