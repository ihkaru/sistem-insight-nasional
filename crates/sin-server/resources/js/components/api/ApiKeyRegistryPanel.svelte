<script lang="ts">
  import Check from "lucide-svelte/icons/check";
  import Copy from "lucide-svelte/icons/copy";
  import KeyRound from "lucide-svelte/icons/key-round";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Trash2 from "lucide-svelte/icons/trash-2";
  import Badge from "@/components/ui/Badge.svelte";

  interface IssuedKeyPayload {
    api_key: string;
    warning: string;
    metadata: {
      key_id: string;
      key_prefix: string;
      app_name: string;
      organization: string;
      scopes: string[];
      rate_limit_per_min: number;
      expires_at: string | null;
      status: string;
      request_count: number;
      last_used_at: string | null;
    };
  }

  interface Props {
    allowedScopes: string[];
    activeKey: string;
    onApplyKey: (rawKey: string) => void;
  }

  let { allowedScopes, activeKey, onApplyKey }: Props = $props();

  let appName = $state("");
  let organization = $state("");
  let purpose = $state("");
  let contactEmail = $state("");
  let selectedScopes = $state<string[]>(["read:all"]);
  let expiresDays = $state(365);
  let websiteHoneypot = $state("");

  let submitting = $state(false);
  let errorMsg = $state<string | null>(null);
  let issued = $state<IssuedKeyPayload | null>(null);
  let copied = $state(false);

  let manageKeyInput = $state("");
  let manageBusy = $state(false);
  let manageResult = $state<string | null>(null);
  let manageError = $state<string | null>(null);

  function toggleScope(sc: string) {
    if (sc === "read:all") {
      selectedScopes = ["read:all"];
      return;
    }
    const withoutAll = selectedScopes.filter((s) => s !== "read:all");
    selectedScopes = withoutAll.includes(sc)
      ? withoutAll.filter((s) => s !== sc)
      : [...withoutAll, sc];
    if (selectedScopes.length === 0) selectedScopes = ["read:all"];
  }

  async function onRegister(ev: SubmitEvent) {
    ev.preventDefault();
    submitting = true;
    errorMsg = null;
    try {
      const res = await fetch("/api/v1/auth/keys/register", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          app_name: appName,
          organization,
          purpose,
          contact_email: contactEmail.trim() || null,
          scopes: selectedScopes,
          expires_in_days: Number(expiresDays) || 365,
          website: websiteHoneypot || null,
        }),
      });
      const data = await res.json();
      if (!res.ok) {
        errorMsg = data.detail || data.message || `Gagal mendaftar (HTTP ${res.status})`;
        return;
      }
      issued = data as IssuedKeyPayload;
      manageKeyInput = issued.api_key;
      onApplyKey(issued.api_key);
    } catch (e) {
      errorMsg = e instanceof Error ? e.message : "Gagal menghubungi server registrasi.";
    } finally {
      submitting = false;
    }
  }

  async function copyKey(val: string) {
    try {
      await navigator.clipboard.writeText(val);
      copied = true;
      setTimeout(() => (copied = false), 1800);
    } catch {
      // Ignore clipboard failure on insecure context
    }
  }

  async function callManage(endpoint: string, method: "GET" | "POST") {
    const key = (manageKeyInput || activeKey).trim();
    if (!key) {
      manageError = "Tempel API key aktif Anda terlebih dahulu.";
      return;
    }
    manageBusy = true;
    manageError = null;
    manageResult = null;
    try {
      const res = await fetch(`/api/v1/auth/keys/${endpoint}`, {
        method,
        headers: { "X-API-Key": key },
      });
      const data = await res.json();
      if (!res.ok) {
        manageError = data.detail || data.message || `HTTP ${res.status}`;
        return;
      }
      if (endpoint === "rotate" && data.api_key) {
        issued = data as IssuedKeyPayload;
        manageKeyInput = data.api_key;
        onApplyKey(data.api_key);
        manageResult = `Rotasi berhasil! Kunci lama dicabut dan kunci baru (${data.metadata?.key_prefix}...) langsung dipasang ke Playground.`;
      } else if (endpoint === "revoke") {
        manageResult = `Kunci (${data.metadata?.key_prefix ?? ""}...) telah dicabut permanen dan tidak bisa digunakan lagi.`;
        if (activeKey === key) onApplyKey("");
      } else {
        manageResult = JSON.stringify(data, null, 2);
      }
    } catch (e) {
      manageError = e instanceof Error ? e.message : "Gagal memproses permintaan kunci.";
    } finally {
      manageBusy = false;
    }
  }
</script>

<div class="ak-grid">
  <form class="card ak-card" onsubmit={onRegister}>
    <div style="display:flex; justify-content:space-between; align-items:center; gap:0.5rem; flex-wrap:wrap">
      <div style="display:flex; align-items:center; gap:0.45rem">
        <KeyRound size={16} />
        <h2 style="margin:0; font-size:1.05rem">1. Daftar API Key Mandiri (Gratis · Instan)</h2>
      </div>
      <Badge tone="ok">SHA-256 · Tampil Sekali</Badge>
    </div>
    <p style="margin:0.35rem 0 0.85rem; font-size:0.84rem; color:var(--ink-muted)">
      Kunci berawalan <code>sin_live_...</code> memberi akses baca penuh ke <strong>seluruh data statistik, observasi JSON/CSV, progres peta jalan, jadwal, dokumen, &amp; peta</strong> tanpa satu pun yang terlewat.
    </p>

    <div class="ak-fields">
      <label class="ak-field">
        <span>Nama Aplikasi / Riset *</span>
        <input type="text" required minlength="2" maxlength="80" bind:value={appName} placeholder="Mis. Dashboard Ekonomi Untan / Skrip R Kemiskinan" />
      </label>
      <label class="ak-field">
        <span>Instansi / Organisasi / Komunitas *</span>
        <input type="text" required minlength="2" maxlength="100" bind:value={organization} placeholder="Mis. Bapperida / Universitas / Media / Peneliti Mandiri" />
      </label>
      <label class="ak-field ak-span">
        <span>Tujuan Penggunaan Data *</span>
        <input type="text" required minlength="5" maxlength="300" bind:value={purpose} placeholder="Mis. Integrasi data makro, peta Desil 1, dan pemantauan target RPJMD 2030" />
      </label>
      <label class="ak-field">
        <span>Email Kontak (Opsional, tidak dipublikasikan)</span>
        <input type="email" maxlength="120" bind:value={contactEmail} placeholder="nama@instansi.go.id" />
      </label>
      <label class="ak-field">
        <span>Masa Berlaku (Hari)</span>
        <input type="number" min="7" max="730" bind:value={expiresDays} />
      </label>
      <input type="text" tabindex="-1" autocomplete="off" bind:value={websiteHoneypot} style="position:absolute; left:-9999px; opacity:0" aria-hidden="true" />
    </div>

    <div style="margin:0.75rem 0">
      <div style="font-size:0.78rem; font-weight:700; color:var(--ink-secondary); margin-bottom:0.35rem">Cakupan Akses (Baca-Saja / Least Privilege):</div>
      <div style="display:flex; flex-wrap:wrap; gap:0.35rem">
        {#each allowedScopes as sc (sc)}
          <button type="button" class="ak-scope" class:is-on={selectedScopes.includes(sc)} onclick={() => toggleScope(sc)}>
            {sc}
          </button>
        {/each}
      </div>
    </div>

    {#if errorMsg}
      <div class="ak-alert is-err"><ShieldAlert size={15} /><span>{errorMsg}</span></div>
    {/if}

    <button type="submit" class="btn btn-primary" disabled={submitting}>
      <KeyRound size={15} />
      <span>{submitting ? "Menerbitkan API Key..." : "Terbitkan API Key Sekarang"}</span>
    </button>

    {#if issued}
      <div class="ak-issued" role="status">
        <div style="display:flex; align-items:center; gap:0.4rem; color:var(--status-ok); font-weight:700; font-size:0.86rem">
          <ShieldCheck size={15} />
          <span>API Key Berhasil Diterbitkan ({issued.metadata.key_prefix}...)</span>
        </div>
        <div class="ak-key-row">
          <code>{issued.api_key}</code>
          <button type="button" class="btn btn-compact btn-primary" onclick={() => copyKey(issued!.api_key)}>
            {#if copied}<Check size={13} /><span>Disalin</span>{:else}<Copy size={13} /><span>Salin</span>{/if}
          </button>
        </div>
        <p style="margin:0.35rem 0 0; font-size:0.78rem; color:var(--ink-secondary)">{issued.warning}</p>
      </div>
    {/if}
  </form>

  <section class="card ak-card" aria-label="Kelola API Key Aktif">
    <h2 style="margin:0 0 0.35rem; font-size:1.05rem">2. Cek Status, Rotasi, atau Cabut Kunci</h2>
    <p style="margin:0 0 0.75rem; font-size:0.84rem; color:var(--ink-muted)">
      Sudah memiliki API key? Tempel di bawah untuk mengecek kuota &amp; riwayat pemakaian (<code>/auth/keys/me</code>), melakukan rotasi berkala, atau mencabut kunci seketika bila bocor.
    </p>
    <label class="ak-field" style="margin-bottom:0.65rem">
      <span>API Key Aktif (<code>X-API-Key</code>)</span>
      <input type="password" bind:value={manageKeyInput} placeholder="sin_live_..." autocomplete="off" />
    </label>
    <div style="display:flex; flex-wrap:wrap; gap:0.45rem; margin-bottom:0.75rem">
      <button type="button" class="btn btn-compact" disabled={manageBusy} onclick={() => { onApplyKey(manageKeyInput.trim()); callManage("me", "GET"); }}>
        <ShieldCheck size={14} /><span>Cek Status &amp; Pasang</span>
      </button>
      <button type="button" class="btn btn-compact btn-quiet" disabled={manageBusy} onclick={() => callManage("rotate", "POST")}>
        <RefreshCw size={14} /><span>Rotasi Kunci</span>
      </button>
      <button type="button" class="btn btn-compact btn-quiet" disabled={manageBusy} onclick={() => callManage("revoke", "POST")}>
        <Trash2 size={14} /><span>Cabut (Killswitch)</span>
      </button>
    </div>
    {#if manageError}
      <div class="ak-alert is-err"><ShieldAlert size={15} /><span>{manageError}</span></div>
    {/if}
    {#if manageResult}
      <pre class="ak-pre">{manageResult}</pre>
    {/if}
  </section>
</div>

<style>
  .ak-grid { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 340px), 1fr)); gap:1rem; margin:1rem 0 1.25rem; }
  .ak-card { padding:1.05rem 1.15rem; position:relative; min-width:0; }
  .ak-fields { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 210px), 1fr)); gap:0.65rem; }
  .ak-span { grid-column:1 / -1; }
  .ak-field { display:flex; flex-direction:column; gap:0.25rem; font-size:0.8rem; font-weight:600; color:var(--ink-secondary); min-width:0; }
  .ak-field input {
    min-height:44px; width:100%; min-width:0; padding:0.5rem 0.65rem; border:1px solid var(--border-control); border-radius:var(--radius-sm, 6px);
    background:var(--bg-page); color:var(--ink-primary); font-size:0.86rem;
  }
  .ak-scope {
    border:1px solid var(--border-control); background:var(--bg-page); color:var(--ink-secondary);
    border-radius:var(--radius-sm); padding:0.34rem 0.68rem; min-height:44px; font-size:0.76rem; font-family:var(--font-mono); cursor:pointer;
  }
  .ak-scope.is-on { background:var(--brand-fill); color:var(--on-brand-fill); border-color:var(--brand-fill); }
  .ak-alert { display:flex; align-items:flex-start; gap:0.45rem; padding:0.55rem 0.75rem; border-radius:6px; font-size:0.82rem; margin:0.6rem 0; overflow-wrap:anywhere; }
  .ak-alert.is-err { background:var(--bg-clay-soft); color:var(--status-err); border:1px solid var(--status-err); }
  .ak-issued { margin-top:0.85rem; padding:0.75rem; border-radius:8px; border:1.5px solid var(--status-ok); background:var(--bg-teal-soft); }
  .ak-key-row { display:flex; align-items:flex-start; justify-content:space-between; gap:0.5rem; margin-top:0.4rem; flex-wrap:wrap; }
  .ak-key-row code { font-family:var(--font-mono); font-size:0.78rem; overflow-wrap:anywhere; min-width:0; flex:1 1 180px; color:var(--ink-primary); }
  .ak-key-row :global(.btn) { flex-shrink:0; }
  .ak-pre { margin:0.5rem 0 0; padding:0.65rem; border-radius:6px; background:var(--bg-page); border:1px solid var(--border-rule); font-family:var(--font-mono); font-size:0.75rem; overflow-x:auto; max-height:220px; }
</style>
