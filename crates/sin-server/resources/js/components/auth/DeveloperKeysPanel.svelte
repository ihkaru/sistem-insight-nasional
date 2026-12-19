<script lang="ts">
  import Check from "lucide-svelte/icons/check";
  import Copy from "lucide-svelte/icons/copy";
  import KeyRound from "lucide-svelte/icons/key-round";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Trash2 from "lucide-svelte/icons/trash-2";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { ApiKeyIssuedResponse, ApiKeyMetadata } from "@/lib/auth-types";

  interface Props {
    allowedScopes: string[];
    defaultOrg: string;
    onPanicDone: () => void;
  }

  let { allowedScopes, defaultOrg, onPanicDone }: Props = $props();

  let keys = $state<ApiKeyMetadata[]>([]);
  let maxKeys = $state(5);
  let loading = $state(true);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);
  let issued = $state<ApiKeyIssuedResponse | null>(null);
  let copied = $state(false);

  let appName = $state("");
  let organization = $state("");
  let purpose = $state("");
  let expiresDays = $state(365);
  let allowedIpsText = $state("");
  let selectedScopes = $state<string[]>(["read:all"]);
  let graceHours = $state(24);
  let busy = $state(false);

  $effect(() => {
    if (!organization && defaultOrg) organization = defaultOrg;
    void loadKeys();
  });

  async function loadKeys() {
    loading = true;
    const res = await authFetch<{ items: ApiKeyMetadata[]; max_api_keys: number }>(
      "/api/v1/auth/account/keys"
    );
    loading = false;
    if (res.ok && res.data) {
      keys = res.data.items;
      maxKeys = res.data.max_api_keys;
    } else if (!res.ok) {
      errorMsg = res.error;
    }
  }

  function toggleScope(sc: string) {
    if (sc === "read:all") {
      selectedScopes = ["read:all"];
      return;
    }
    const base = selectedScopes.filter((s) => s !== "read:all");
    selectedScopes = base.includes(sc) ? base.filter((s) => s !== sc) : [...base, sc];
    if (selectedScopes.length === 0) selectedScopes = ["read:all"];
  }

  async function onCreate(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const allowed_ips = allowedIpsText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const res = await authFetch<ApiKeyIssuedResponse>("/api/v1/auth/account/keys", {
      method: "POST",
      body: JSON.stringify({
        app_name: appName,
        organization,
        purpose,
        scopes: selectedScopes,
        allowed_ips,
        expires_in_days: Number(expiresDays) || 365,
      }),
    });
    busy = false;
    if (!res.ok || !res.data) {
      errorMsg = res.error ?? "Gagal menerbitkan API key.";
      return;
    }
    issued = res.data;
    appName = "";
    purpose = "";
    allowedIpsText = "";
    await loadKeys();
  }

  async function rotateKey(keyId: string) {
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<ApiKeyIssuedResponse>(`/api/v1/auth/account/keys/${keyId}/rotate`, {
      method: "POST",
      body: JSON.stringify({ grace_hours: Number(graceHours) || 0 }),
    });
    busy = false;
    if (!res.ok || !res.data) {
      errorMsg = res.error ?? "Gagal merotasi kunci.";
      return;
    }
    issued = res.data;
    okMsg = `Rotasi berhasil dengan grace period ${graceHours} jam.`;
    await loadKeys();
  }

  async function revokeKey(keyId: string) {
    busy = true;
    errorMsg = null;
    const res = await authFetch(`/api/v1/auth/account/keys/${keyId}/revoke`, { method: "POST" });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal mencabut kunci.";
      return;
    }
    okMsg = "API key telah dicabut seketika.";
    await loadKeys();
  }

  async function panicRevokeAll() {
    busy = true;
    errorMsg = null;
    const res = await authFetch<{ message?: string }>("/api/v1/auth/account/panic-revoke", {
      method: "POST",
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal menjalankan pencabutan darurat.";
      return;
    }
    onPanicDone();
  }

  async function copyKey(val: string) {
    try {
      await navigator.clipboard.writeText(val);
      copied = true;
      setTimeout(() => (copied = false), 1800);
    } catch {
      // Clipboard optional on non-HTTPS context
    }
  }
</script>

<section class="auth-panel">
  <div style="display:flex; justify-content:space-between; align-items:center; gap:0.5rem; flex-wrap:wrap">
    <div>
      <h2>Kelola API Key v2 ({keys.filter((k) => k.status === "active" || k.status === "rotating").length}/{maxKeys} Aktif)</h2>
      <p class="auth-muted">
        Format baru <code>sin_live_...</code> dilengkapi checksum CRC32, rotasi tanpa <em>downtime</em>, pembatasan IP/CIDR opsional, dan cakupan baca granular.
      </p>
    </div>
    <button type="button" class="auth-btn is-danger" disabled={busy} onclick={panicRevokeAll}>
      <ShieldAlert size={15} /><span>Tombol Panik: Cabut Semua</span>
    </button>
  </div>

  {#if errorMsg}
    <div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>
  {/if}
  {#if okMsg}
    <div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>
  {/if}

  {#if issued}
    <div class="auth-secret-box" role="status">
      <strong>Kunci Baru Diterbitkan (tampil satu kali)</strong>
      <div class="auth-btn-row" style="margin-top:0.45rem; justify-content:space-between">
        <code>{issued.api_key}</code>
        <button type="button" class="auth-btn is-primary" onclick={() => copyKey(issued!.api_key)}>
          {#if copied}<Check size={14} /><span>Disalin</span>{:else}<Copy size={14} /><span>Salin</span>{/if}
        </button>
      </div>
      <p class="auth-muted" style="margin:0.35rem 0 0">{issued.warning}</p>
    </div>
  {/if}

  <form onsubmit={onCreate} style="margin:1rem 0 1.25rem; border-top:1px solid var(--border-rule); padding-top:1rem">
    <div class="auth-form-grid">
      <label class="auth-field">
        <span>Nama Aplikasi *</span>
        <input type="text" required minlength="2" maxlength="80" bind:value={appName} placeholder="Mis. Dashboard Ekonomi OPD" />
      </label>
      <label class="auth-field">
        <span>Instansi *</span>
        <input type="text" required minlength="2" maxlength="100" bind:value={organization} />
      </label>
      <label class="auth-field auth-span">
        <span>Tujuan Penggunaan *</span>
        <input type="text" required minlength="5" maxlength="300" bind:value={purpose} placeholder="Analisis makro, peta kemiskinan, atau pelaporan rutin" />
      </label>
      <label class="auth-field">
        <span>Allowlist IP / CIDR (opsional, pisah koma)</span>
        <input type="text" bind:value={allowedIpsText} placeholder="203.0.113.5, 10.20.0.0/16" />
      </label>
      <label class="auth-field">
        <span>Masa Berlaku (7–730 hari)</span>
        <input type="number" min="7" max="730" bind:value={expiresDays} />
      </label>
    </div>
    <div style="margin:0.75rem 0">
      <div class="auth-kpi-label" style="margin-bottom:0.35rem">Cakupan Akses (Least Privilege):</div>
      <div class="auth-btn-row">
        {#each allowedScopes as sc (sc)}
          <button type="button" class="auth-scope" class:is-on={selectedScopes.includes(sc)} onclick={() => toggleScope(sc)}>
            {sc}
          </button>
        {/each}
      </div>
    </div>
    <div class="auth-btn-row">
      <button type="submit" class="auth-btn is-primary" disabled={busy}>
        <KeyRound size={15} /><span>{busy ? "Menerbitkan..." : "Terbitkan API Key v2"}</span>
      </button>
      <label class="auth-field" style="flex-direction:row; align-items:center; gap:0.45rem">
        <span>Grace rotasi (jam):</span>
        <input type="number" min="0" max="168" bind:value={graceHours} style="width:84px" />
      </label>
    </div>
  </form>

  {#if loading}
    <p class="auth-muted">Memuat daftar API key...</p>
  {:else if keys.length === 0}
    <p class="auth-muted">Belum ada API key yang terikat ke akun ini. Terbitkan kunci pertama Anda di atas.</p>
  {:else}
    <div class="auth-grid">
      {#each keys as k (k.key_id)}
        <article class="auth-item-card">
          <div style="display:flex; justify-content:space-between; gap:0.5rem; align-items:center; flex-wrap:wrap">
            <strong>{k.app_name}</strong>
            <Badge tone={statusTone(k.status)}>{k.status}</Badge>
          </div>
          <div class="auth-mono">{k.key_prefix}… · {k.rate_limit_per_min}/mnt</div>
          <div class="auth-muted" style="margin:0">
            Cakupan: <code>{k.scopes.join(", ")}</code><br />
            Permintaan: <strong>{k.request_count}</strong> · Error: {k.error_count} · Rate-limit: {k.rate_limit_hits}<br />
            Terakhir dipakai: {formatShortTime(k.last_used_at)} · IP: {k.last_used_ip ?? "–"}<br />
            Kedaluwarsa: {formatShortTime(k.expires_at)}
            {#if k.grace_until}<br />Grace hingga: <strong>{formatShortTime(k.grace_until)}</strong>{/if}
            {#if k.allowed_ips.length > 0}<br />Allowlist: <code>{k.allowed_ips.join(", ")}</code>{/if}
          </div>
          {#if k.status !== "revoked"}
            <div class="auth-btn-row">
              <button type="button" class="auth-btn" disabled={busy} onclick={() => rotateKey(k.key_id)}>
                <RefreshCw size={14} /><span>Rotasi</span>
              </button>
              <button type="button" class="auth-btn is-danger" disabled={busy} onclick={() => revokeKey(k.key_id)}>
                <Trash2 size={14} /><span>Cabut</span>
              </button>
            </div>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
</section>
