<script lang="ts">
  import LifeBuoy from "lucide-svelte/icons/life-buoy";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { IncidentRecord } from "@/lib/auth-types";

  interface Props {
    authenticated: boolean;
    defaultEmail?: string;
  }

  let { authenticated, defaultEmail = "" }: Props = $props();

  let tickets = $state<IncidentRecord[]>([]);
  let category = $state("key_leak");
  let severity = $state("high");
  let keyId = $state("");
  let reporterEmail = $state("");
  let title = $state("");
  let description = $state("");
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);

  $effect(() => {
    if (!reporterEmail && defaultEmail) reporterEmail = defaultEmail;
    if (authenticated) void loadTickets();
  });

  async function loadTickets() {
    const res = await authFetch<{ items: IncidentRecord[] }>("/api/v1/auth/incidents");
    if (res.ok && res.data) tickets = res.data.items;
  }

  async function onSubmit(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<IncidentRecord>("/api/v1/auth/incidents", {
      method: "POST",
      body: JSON.stringify({
        category,
        severity,
        key_id: keyId.trim() || null,
        reporter_email: reporterEmail.trim() || null,
        title,
        description,
      }),
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal mengirim laporan insiden.";
      return;
    }
    title = "";
    description = "";
    keyId = "";
    okMsg = `Laporan diterima dengan nomor tiket ${res.data?.incident_id ?? ""}.`;
    if (authenticated) await loadTickets();
  }
</script>

<section class="auth-panel">
  <h2>Pusat Insiden, Banding, &amp; Permintaan Kuota</h2>
  <p class="auth-muted">
    Laporkan kunci yang dicurigai bocor, ajukan kenaikan kuota, banding penangguhan akun, atau kendala integrasi. Jangan tuliskan kata sandi, API key mentah, atau data pribadi warga (<code>EA-02</code>).
  </p>

  {#if errorMsg}
    <div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>
  {/if}
  {#if okMsg}
    <div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>
  {/if}

  <form onsubmit={onSubmit} class="auth-form-grid">
    <label class="auth-field">
      <span>Kategori</span>
      <select bind:value={category}>
        <option value="key_leak">Kebocoran Kunci</option>
        <option value="quota_increase">Kenaikan Kuota</option>
        <option value="suspension_appeal">Banding Penangguhan</option>
        <option value="password_recovery">Pemulihan Akun</option>
        <option value="technical_issue">Kendala Teknis</option>
      </select>
    </label>
    <label class="auth-field">
      <span>Tingkat Keparahan</span>
      <select bind:value={severity}>
        <option value="low">Rendah</option>
        <option value="normal">Normal</option>
        <option value="high">Tinggi</option>
        <option value="critical">Kritis</option>
      </select>
    </label>
    <label class="auth-field">
      <span>ID Kunci Terkait (opsional)</span>
      <input type="text" bind:value={keyId} placeholder="key_..." />
    </label>
    <label class="auth-field">
      <span>Email Kontak (opsional)</span>
      <input type="email" bind:value={reporterEmail} placeholder="nama@instansi.go.id" />
    </label>
    <label class="auth-field auth-span">
      <span>Ringkasan Masalah *</span>
      <input type="text" required minlength="4" maxlength="140" bind:value={title} placeholder="Mis. Mohon kenaikan kuota untuk integrasi dashboard OPD" />
    </label>
    <label class="auth-field auth-span">
      <span>Uraian Lengkap *</span>
      <textarea required minlength="10" maxlength="1500" bind:value={description} placeholder="Jelaskan kronologi tanpa menyertakan API key mentah atau data individu."></textarea>
    </label>
    <div class="auth-btn-row auth-span">
      <button type="submit" class="auth-btn is-accent" disabled={busy}>
        <LifeBuoy size={15} /><span>{busy ? "Mengirim..." : "Kirim Tiket"}</span>
      </button>
    </div>
  </form>

  {#if authenticated && tickets.length > 0}
    <div class="auth-grid" style="margin-top:1.1rem">
      {#each tickets as t (t.incident_id)}
        <article class="auth-item-card">
          <div style="display:flex; justify-content:space-between; gap:0.4rem; flex-wrap:wrap">
            <strong>{t.title}</strong>
            <Badge tone={statusTone(t.status)}>{t.status}</Badge>
          </div>
          <div class="auth-muted" style="margin:0">
            <code>{t.incident_id}</code> · {t.category} · {formatShortTime(t.created_at)}<br />
            {t.description}
            {#if t.resolution_note}<br /><strong>Tindak lanjut admin:</strong> {t.resolution_note}{/if}
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>
