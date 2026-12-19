<script lang="ts">
  import LifeBuoy from "lucide-svelte/icons/life-buoy";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { IncidentRecord } from "@/lib/auth-types";

  interface Props {
    adminEnvKey: string;
    canMutate: boolean;
    onChanged: () => void;
  }

  let { adminEnvKey, canMutate, onChanged }: Props = $props();

  let tickets = $state<IncidentRecord[]>([]);
  let statusFilter = $state("open");
  let notes = $state<Record<string, string>>({});
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);

  $effect(() => {
    void statusFilter;
    void loadTickets();
  });

  async function loadTickets() {
    const qs = statusFilter === "all" ? "" : `?status=${statusFilter}`;
    const res = await authFetch<{ items: IncidentRecord[] }>(
      `/api/v1/admin/auth/incidents${qs}`,
      {},
      adminEnvKey
    );
    if (res.ok && res.data) {
      tickets = res.data.items;
      errorMsg = null;
    } else {
      errorMsg = res.error;
    }
  }

  async function updateTicket(t: IncidentRecord, nextStatus: string) {
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch(
      `/api/v1/admin/auth/incidents/${t.incident_id}`,
      {
        method: "PATCH",
        body: JSON.stringify({
          status: nextStatus,
          resolution_note: notes[t.incident_id]?.trim() || null,
        }),
      },
      adminEnvKey
    );
    busy = false;
    if (!res.ok) errorMsg = res.error;
    else {
      okMsg = `Tiket ${t.incident_id} diperbarui menjadi ${nextStatus}.`;
      await loadTickets();
      onChanged();
    }
  }
</script>

<section class="auth-panel">
  <div style="display:flex; justify-content:space-between; gap:0.65rem; flex-wrap:wrap; align-items:center">
    <h2 style="display:flex; align-items:center; gap:0.45rem; margin:0"><LifeBuoy size={18} /> Antrean Tiket Insiden &amp; Banding</h2>
    <div class="auth-btn-row">
      <select bind:value={statusFilter} class="auth-btn" aria-label="Filter status tiket">
        <option value="open">Terbuka</option>
        <option value="in_review">Sedang Ditinjau</option>
        <option value="resolved">Selesai</option>
        <option value="rejected">Ditolak</option>
        <option value="all">Semua</option>
      </select>
      <button type="button" class="auth-btn" onclick={loadTickets}><RefreshCw size={14} /><span>Muat</span></button>
    </div>
  </div>

  {#if errorMsg}<div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>{/if}
  {#if okMsg}<div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>{/if}

  {#if tickets.length === 0}
    <p class="auth-muted" style="margin-top:0.85rem">Tidak ada tiket pada filter ini.</p>
  {:else}
    <div class="auth-grid" style="margin-top:0.85rem">
      {#each tickets as t (t.incident_id)}
        <article class="auth-item-card">
          <div style="display:flex; justify-content:space-between; gap:0.4rem; flex-wrap:wrap; align-items:center">
            <strong>{t.title}</strong>
            <div class="auth-btn-row">
              <Badge tone={t.severity === "critical" || t.severity === "high" ? "err" : "neutral"}>{t.severity}</Badge>
              <Badge tone={statusTone(t.status)}>{t.status}</Badge>
            </div>
          </div>
          <div class="auth-muted" style="margin:0">
            <code>{t.incident_id}</code> · {t.category} · {formatShortTime(t.created_at)}<br />
            Pelapor: <code>{t.reporter_email ?? t.user_id ?? "anonim"}</code>
            {#if t.key_id} · Kunci: <code>{t.key_id}</code>{/if}<br />
            {t.description}
          </div>
          {#if canMutate}
            <input
              type="text"
              placeholder="Catatan tindak lanjut / alasan resolusi..."
              value={notes[t.incident_id] ?? t.resolution_note ?? ""}
              oninput={(e) => (notes[t.incident_id] = (e.currentTarget as HTMLInputElement).value)}
              style="min-height:40px; padding:0.4rem 0.65rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-sheet); color:var(--ink-primary)"
            />
            <div class="auth-btn-row">
              <button type="button" class="auth-btn" disabled={busy} onclick={() => updateTicket(t, "in_review")}>Tinjau</button>
              <button type="button" class="auth-btn is-primary" disabled={busy} onclick={() => updateTicket(t, "resolved")}>Selesaikan</button>
              <button type="button" class="auth-btn is-danger" disabled={busy} onclick={() => updateTicket(t, "rejected")}>Tolak</button>
            </div>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
</section>
