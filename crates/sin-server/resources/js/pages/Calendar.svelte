<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import Copy from "lucide-svelte/icons/copy";
  import Check from "lucide-svelte/icons/check";
  import CalendarCheck2 from "lucide-svelte/icons/calendar-check-2";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import KpiStrip from "@/components/ui/KpiStrip.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
  import { copyShareUrl, currentTaxonomy, normalizeRole, roleLabel } from "@/lib/roles";
  import type { PublicCalendarItem, RoleOption } from "@/lib/types";

  interface Props {
    active_role: string;
    last_verified: string;
    total_events: number;
    needs_confirmation_count: number;
    roles: RoleOption[];
    events: PublicCalendarItem[];
    calendar_feedback_count: number;
  }

  let {
    active_role,
    last_verified,
    total_events,
    needs_confirmation_count,
    roles,
    events,
    calendar_feedback_count,
  }: Props = $props();

  let selectedRole = $state("semua");
  let windowFilter = $state("all");
  let categoryFilter = $state("all");
  let search = $state("");
  let onlyConfirm = $state(false);
  let prefill = $state("");
  let copied = $state(false);

  $effect(() => {
    selectedRole = normalizeRole(active_role) || "semua";
  });

  const filtered = $derived(
    events.filter((ev) => {
      if (selectedRole !== "semua" && !ev.roles.includes(selectedRole)) return false;
      if (windowFilter !== "all" && ev.window_bucket !== windowFilter) return false;
      if (categoryFilter !== "all" && ev.category !== categoryFilter) return false;
      if (onlyConfirm && !ev.needs_local_confirmation) return false;
      const q = search.trim().toLowerCase();
      if (q) {
        const hay = `${ev.title} ${ev.legal_basis.join(" ")} ${ev.owner_labels.join(" ")} ${ev.schedule_label} ${ev.category_label}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    })
  );

  const tax = $derived(currentTaxonomy());
  const windowOptions = $derived(tax?.calendar_windows ?? []);
  const categoryOptions = $derived(tax?.calendar_categories ?? []);

  const kpis = $derived([
    { label: "Total Jadwal Terdaftar", value: total_events, note: "Selaras dasar hukum & siklus resmi" },
    { label: "Perlu Konfirmasi Lokal", value: needs_confirmation_count, note: "Tanggal pasti Mempawah dapat diusulkan" },
    { label: "Ditampilkan Saat Ini", value: filtered.length, note: roleLabel(selectedRole) },
    { label: "Konfirmasi Tercatat", value: calendar_feedback_count, note: "Tersimpan permanen di basis data" },
  ]);

  function onRoleClick(roleId: string) {
    selectedRole = roleId;
    const url = new URL(window.location.href);
    if (roleId === "semua") url.searchParams.delete("peran");
    else url.searchParams.set("peran", roleId);
    window.history.replaceState(null, "", url.pathname + url.search);
  }

  function triggerConfirm(ev: PublicCalendarItem) {
    prefill = `[${ev.id}] ${ev.title} — Jadwal lokal Mempawah: `;
    document.getElementById("konfirmasi")?.scrollIntoView({ behavior: "smooth" });
  }

  async function onCopy() {
    const ok = await copyShareUrl(window.location.href);
    if (ok) {
      copied = true;
      setTimeout(() => { copied = false; }, 1600);
    }
  }
</script>

<AppShell title="Kalender Tenggat Lintas Peran · Kabupaten Mempawah" activePath="/kalender" activeRole={selectedRole}>
  <main class="container">
    <section class="hero">
      <div class="hero-kicker">Sumber Tunggal Terverifikasi ({last_verified}) · {total_events} Jadwal Resmi</div>
      <h1>Kalender Tenggat &amp; Kegiatan Rutin Lintas Peran</h1>
      <p class="hero-lead">
        Lihat keseluruhan jadwal perencanaan, tata kelola data, TPID, rilis statistik, dan desa secara utuh — atau saring langsung sesuai peran Anda.
      </p>
      <div class="masthead-actions">
        <Link href={selectedRole === "semua" ? "/timeline" : `/timeline?peran=${selectedRole}`} class="btn btn-teal">
          <GanttChartSquare size={15} />
          <span>Buka Tampilan Timeline Jira</span>
        </Link>
        <button type="button" class="btn btn-quiet" onclick={onCopy}>
          {#if copied}<Check size={14} /><span>Tersalin</span>{:else}<Copy size={14} /><span>Salin Tautan Filter</span>{/if}
        </button>
      </div>
      <KpiStrip items={kpis} />
    </section>

    <section class="control-panel" aria-label="Saringan Kalender">
      <div class="control-group">
        <div class="control-label">Saring Menurut Peran</div>
        <div class="filter-bar">
          <button type="button" class="filter-chip" aria-pressed={selectedRole === "semua"} onclick={() => onRoleClick("semua")}>
            Semua Peran ({total_events})
          </button>
          {#each roles as r (r.id)}
            <button type="button" class="filter-chip" aria-pressed={selectedRole === r.id} onclick={() => onRoleClick(r.id)}>
              {r.short_label} ({r.event_count})
            </button>
          {/each}
        </div>
      </div>

      <div class="control-row">
        <div class="control-group">
          <label class="control-label" for="cal-win">Jendela Waktu</label>
          <select id="cal-win" class="control-select" bind:value={windowFilter}>
            <option value="all">Semua Jendela</option>
            {#each windowOptions as wo (wo.key)}
              <option value={wo.key}>{wo.label}</option>
            {/each}
          </select>
        </div>
        <div class="control-group">
          <label class="control-label" for="cal-cat">Kategori Siklus</label>
          <select id="cal-cat" class="control-select" bind:value={categoryFilter}>
            <option value="all">Semua Kategori</option>
            {#each categoryOptions as co (co.key)}
              <option value={co.key}>{co.label}</option>
            {/each}
          </select>
        </div>
        <div class="control-group control-group-grow">
          <label class="control-label" for="cal-q">Cari Jadwal / Dasar Hukum</label>
          <input id="cal-q" type="search" class="control-input" bind:value={search} placeholder="Mis. Musrenbang, RKP Desa, TPID, LKPJ..." />
        </div>
      </div>

      <div class="control-toggles">
        <label class="checkbox-pill">
          <input type="checkbox" bind:checked={onlyConfirm} />
          <span>Hanya tampilkan jadwal yang perlu konfirmasi tanggal lokal Mempawah</span>
        </label>
      </div>
    </section>

    <section class="cal-list" aria-live="polite">
      {#each filtered as ev (ev.id)}
        <article class="cal-card" class:is-urgent={ev.window_bucket === "des-2026"} animate:flip={{ duration: 220 }} transition:fade={{ duration: 120 }}>
          <div class="cal-card-head">
            <div class="card-meta" style="margin:0;">
              <Badge tone={ev.window_bucket === "des-2026" ? "warn" : "ok"}>{ev.schedule_label}</Badge>
              <Badge tone="neutral">{ev.window_label}</Badge>
              <Badge tone={ev.needs_local_confirmation ? "warn" : "neutral"}>{ev.verification_label}</Badge>
            </div>
            <span class="mono" style="font-size:0.74rem; color:var(--ink-muted);">{ev.category_label}</span>
          </div>
          <h2 class="cal-card-title">{ev.title}</h2>
          <div style="font-size:0.88rem; color:var(--ink-secondary); margin-bottom:0.5rem;">
            <div><strong>Peran terlibat:</strong> {ev.owner_labels.join(", ")}</div>
            {#if ev.legal_basis.length > 0}
              <div><strong>Dasar hukum:</strong> {ev.legal_basis.join(" · ")}</div>
            {/if}
          </div>
          {#if ev.notes}<p class="cal-note">{ev.notes}</p>{/if}
          <div class="cal-card-foot">
            <div style="display:flex; gap:0.45rem; flex-wrap:wrap;">
              {#each ev.related_insights as li}
                <Link href={`/insight/${li.slug}`} class="btn btn-teal btn-compact">Bahan: {li.label}</Link>
              {/each}
            </div>
            {#if ev.needs_local_confirmation}
              <button type="button" class="btn btn-compact" onclick={() => triggerConfirm(ev)}>
                <CalendarCheck2 size={14} />
                <span>Konfirmasi Jadwal Lokal</span>
              </button>
            {/if}
          </div>
        </article>
      {:else}
        <p class="empty-state">Tidak ada jadwal yang cocok dengan kombinasi saringan saat ini.</p>
      {/each}
    </section>

    <FeedbackForm
      slug="kalender-tenggat"
      surface="calendar"
      heading="Konfirmasi Jadwal Lokal Kabupaten Mempawah"
      intro="Mengetahui jadwal pasti rapat TPID, Forum SDI, Musrenbang, atau kalender rilis OPD di Mempawah? Tuliskan di sini."
      showVerdict={false}
      defaultVerdict="tambah_konteks"
      prefillComment={prefill}
      placeholder="Contoh: Rapat rutin TPID Mempawah dilaksanakan setiap hari Rabu pukul 09.00 WIB."
      submitLabel="Kirim Konfirmasi Jadwal"
      feedbackCount={calendar_feedback_count}
    />
  </main>
</AppShell>
