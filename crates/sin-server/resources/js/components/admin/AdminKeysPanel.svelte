<script lang="ts">
  import KeyRound from "lucide-svelte/icons/key-round";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Trash2 from "lucide-svelte/icons/trash-2";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { ApiKeyMetadata } from "@/lib/auth-types";

  interface Props {
    adminEnvKey: string;
    canMutate: boolean;
    onChanged: () => void;
  }

  let { adminEnvKey, canMutate, onChanged }: Props = $props();

  let keys = $state<ApiKeyMetadata[]>([]);
  let statusFilter = $state("all");
  let queryText = $state("");
  let limitDraft = $state<Record<string, number>>({});
  let ipDraft = $state<Record<string, string>>({});
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);

  $effect(() => {
    void statusFilter;
    void loadKeys();
  });

  async function loadKeys() {
    const qs = new URLSearchParams();
    if (statusFilter !== "all") qs.set("status", statusFilter);
    if (queryText.trim()) qs.set("q", queryText.trim());
    const res = await authFetch<{ items: ApiKeyMetadata[] }>(
      `/api/v1/admin/auth/keys?${qs.toString()}`,
      {},
      adminEnvKey
    );
    if (res.ok && res.data) {
      keys = res.data.items;
      errorMsg = null;
    } else {
      errorMsg = res.error;
    }
  }

  async function saveLimits(k: ApiKeyMetadata) {
    busy = true;
    errorMsg = null;
    okMsg = null;
    const rate_limit_per_min = Number(limitDraft[k.key_id] ?? k.rate_limit_per_min);
    const ipsRaw = ipDraft[k.key_id] ?? k.allowed_ips.join(", ");
    const allowed_ips = ipsRaw.split(",").map((s) => s.trim()).filter(Boolean);
    const res = await authFetch(
      `/api/v1/admin/auth/keys/${k.key_id}`,
      { method: "PATCH", body: JSON.stringify({ rate_limit_per_min, allowed_ips }) },
      adminEnvKey
    );
    busy = false;
    if (!res.ok) errorMsg = res.error;
    else {
      okMsg = `Pengaturan kunci ${k.key_prefix}… disimpan.`;
      await loadKeys();
    }
  }

  async function revokeKey(k: ApiKeyMetadata) {
    busy = true;
    const res = await authFetch(
      `/api/v1/admin/auth/keys/${k.key_id}/revoke`,
      { method: "POST" },
      adminEnvKey
    );
    busy = false;
    if (!res.ok) errorMsg = res.error;
    else {
      okMsg = `Kunci ${k.key_prefix}… dicabut darurat.`;
      await loadKeys();
      onChanged();
    }
  }
</script>

<section class="auth-panel">
  <div style="display:flex; justify-content:space-between; gap:0.65rem; flex-wrap:wrap; align-items:center">
    <h2 style="display:flex; align-items:center; gap:0.45rem; margin:0"><KeyRound size={18} /> Registri Seluruh API Key</h2>
    <div class="auth-btn-row">
      <select bind:value={statusFilter} class="auth-btn" aria-label="Filter status kunci">
        <option value="all">Semua</option>
        <option value="active">Aktif</option>
        <option value="rotating">Rotating (Grace)</option>
        <option value="revoked">Dicabut</option>
      </select>
      <input
        type="search"
        bind:value={queryText}
        placeholder="Cari aplikasi/prefiks..."
        style="min-height:44px; padding:0.4rem 0.7rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
      />
      <button type="button" class="auth-btn" onclick={loadKeys}><RefreshCw size={14} /><span>Muat</span></button>
    </div>
  </div>

  {#if errorMsg}<div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>{/if}
  {#if okMsg}<div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>{/if}

  <div class="auth-table-wrap" style="margin-top:0.85rem">
    <table class="auth-table" data-ui-chrome>
      <thead>
        <tr>
          <th>Aplikasi &amp; Pemilik</th>
          <th>Status &amp; Trafik</th>
          <th>Kuota &amp; IP Allowlist</th>
          <th>Aksi</th>
        </tr>
      </thead>
      <tbody>
        {#each keys as k (k.key_id)}
          <tr>
            <td>
              <strong>{k.app_name}</strong><br />
              <span class="auth-mono">{k.key_prefix}…</span><br />
              <span class="auth-muted" style="margin:0">{k.owner_email ?? "registrasi-cepat"} · {k.organization}</span>
            </td>
            <td>
              <Badge tone={statusTone(k.status)}>{k.status}</Badge><br />
              <span class="auth-mono">req={k.request_count} err={k.error_count} rl={k.rate_limit_hits}</span><br />
              <span class="auth-muted" style="margin:0">{formatShortTime(k.last_used_at)} · {k.last_used_ip ?? "–"}</span>
            </td>
            <td>
              {#if canMutate && k.status !== "revoked"}
                <div style="display:flex; flex-direction:column; gap:0.35rem">
                  <input
                    type="number"
                    min="10"
                    max="10000"
                    value={limitDraft[k.key_id] ?? k.rate_limit_per_min}
                    oninput={(e) => (limitDraft[k.key_id] = Number((e.currentTarget as HTMLInputElement).value))}
                    style="width:110px; min-height:36px; padding:0.25rem 0.5rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
                    aria-label="Rate limit per menit"
                  />
                  <input
                    type="text"
                    placeholder="IP/CIDR pisah koma"
                    value={ipDraft[k.key_id] ?? k.allowed_ips.join(", ")}
                    oninput={(e) => (ipDraft[k.key_id] = (e.currentTarget as HTMLInputElement).value)}
                    style="min-width:170px; min-height:36px; padding:0.25rem 0.5rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
                    aria-label="IP allowlist"
                  />
                </div>
              {:else}
                <span class="auth-mono">{k.rate_limit_per_min}/mnt · {k.allowed_ips.join(", ") || "semua IP"}</span>
              {/if}
            </td>
            <td>
              {#if canMutate && k.status !== "revoked"}
                <div class="auth-btn-row">
                  <button type="button" class="auth-btn is-primary" disabled={busy} onclick={() => saveLimits(k)}>Simpan</button>
                  <button type="button" class="auth-btn is-danger" disabled={busy} onclick={() => revokeKey(k)}>
                    <Trash2 size={14} /><span>Cabut</span>
                  </button>
                </div>
              {:else}
                <span class="auth-muted">{k.revoke_reason ?? "–"}</span>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
