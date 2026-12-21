<script lang="ts">
  import type { RoleOption } from "@/lib/types";

  interface FilterOption {
    key: string;
    label: string;
  }

  interface Props {
    execOptions: FilterOption[];
    tierOptions: FilterOption[];
    execCountMap: Record<string, number>;
    tierCountMap: Record<string, number>;
    roles: RoleOption[];
    execFilter: string;
    tierFilter: string;
    roleFilter: string;
    search: string;
    onlyReady: boolean;
    matchedCount: number;
    onExecChange: (val: string) => void;
    onTierChange: (val: string) => void;
    onRoleChange: (val: string) => void;
    onSearchChange: (val: string) => void;
    onOnlyReadyChange: (val: boolean) => void;
  }

  let {
    execOptions,
    tierOptions,
    execCountMap,
    tierCountMap,
    roles,
    execFilter,
    tierFilter,
    roleFilter,
    search,
    onlyReady,
    matchedCount,
    onExecChange,
    onTierChange,
    onRoleChange,
    onSearchChange,
    onOnlyReadyChange,
  }: Props = $props();
</script>

<section class="control-panel" aria-label="Saringan Peta Jalan">
  <div class="control-group">
    <div class="control-label">Pelaksana &amp; Status</div>
    <div class="filter-bar">
      {#each execOptions as ex (ex.key)}
        <button
          type="button"
          class="filter-chip"
          aria-pressed={execFilter === ex.key}
          onclick={() => onExecChange(ex.key)}
        >
          {ex.label} ({execCountMap[ex.key] ?? 0})
        </button>
      {/each}
    </div>
  </div>

  <div class="control-row">
    <div class="control-group">
      <label class="control-label" for="rm-tier">Prioritas</label>
      <select
        id="rm-tier"
        class="control-select"
        value={tierFilter}
        onchange={(e) => onTierChange(e.currentTarget.value)}
      >
        <option value="all">Semua Prioritas</option>
        {#each tierOptions as tr (tr.key)}
          <option value={tr.key}>
            {tr.label}{tierCountMap[tr.key] !== undefined ? ` (${tierCountMap[tr.key]})` : ""}
          </option>
        {/each}
      </select>
    </div>

    <div class="control-group">
      <label class="control-label" for="rm-role">Peran Terlibat</label>
      <select
        id="rm-role"
        class="control-select"
        value={roleFilter}
        onchange={(e) => onRoleChange(e.currentTarget.value)}
      >
        <option value="semua">Semua Peran</option>
        {#each roles as r (r.id)}
          <option value={r.id}>{r.short_label}</option>
        {/each}
      </select>
    </div>

    <div class="control-group control-group-grow">
      <label class="control-label" for="rm-q">Cari ID / Judul Fase</label>
      <input
        id="rm-q"
        type="search"
        class="control-input"
        value={search}
        oninput={(e) => onSearchChange(e.currentTarget.value)}
        placeholder="Mis. PH-0016, EPSS, Diskominfo, laporan..."
      />
    </div>
  </div>

  <div class="control-toggles">
    <label class="checkbox-pill">
      <input
        type="checkbox"
        checked={onlyReady}
        onchange={(e) => onOnlyReadyChange(e.currentTarget.checked)}
      />
      <span>Hanya tampilkan tugas yang siap dikerjakan (tidak terblokir prasyarat)</span>
    </label>
    <span class="wave-sub"><strong>{matchedCount}</strong> item ditampilkan</span>
  </div>
</section>
