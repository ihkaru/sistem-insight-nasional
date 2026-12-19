<script lang="ts">
  import History from "lucide-svelte/icons/history";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { AuditLogEntry } from "@/lib/auth-types";

  interface Props {
    adminEnvKey: string;
  }

  let { adminEnvKey }: Props = $props();

  let logs = $state<AuditLogEntry[]>([]);
  let actionFilter = $state("");
  let errorMsg = $state<string | null>(null);

  $effect(() => {
    void loadLogs();
  });

  async function loadLogs() {
    const qs = actionFilter.trim() ? `?action=${encodeURIComponent(actionFilter.trim())}` : "";
    const res = await authFetch<{ items: AuditLogEntry[] }>(
      `/api/v1/admin/auth/audit-logs${qs}`,
      {},
      adminEnvKey
    );
    if (res.ok && res.data) {
      logs = res.data.items;
      errorMsg = null;
    } else {
      errorMsg = res.error;
    }
  }
</script>

<section class="auth-panel">
  <div style="display:flex; justify-content:space-between; gap:0.65rem; flex-wrap:wrap; align-items:center">
    <h2 style="display:flex; align-items:center; gap:0.45rem; margin:0"><History size={18} /> Audit Log Keamanan Imutabel</h2>
    <div class="auth-btn-row">
      <input
        type="text"
        bind:value={actionFilter}
        placeholder="Filter aksi (mis. auth.login)"
        style="min-height:44px; padding:0.4rem 0.7rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
      />
      <button type="button" class="auth-btn" onclick={loadLogs}><RefreshCw size={14} /><span>Muat</span></button>
    </div>
  </div>
  <p class="auth-muted" style="margin-top:0.35rem">
    Seluruh alamat IP disamarkan sesuai prinsip <code>EA-02</code>. Kata sandi, token sesi, dan API key mentah tidak pernah dicatat.
  </p>

  {#if errorMsg}<div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>{/if}

  <div class="auth-table-wrap">
    <table class="auth-table" data-ui-chrome>
      <thead>
        <tr>
          <th>Waktu</th>
          <th>Aksi &amp; Hasil</th>
          <th>Pelaku</th>
          <th>Target &amp; IP</th>
        </tr>
      </thead>
      <tbody>
        {#each logs as a (a.audit_id)}
          <tr>
            <td class="auth-mono">{formatShortTime(a.created_at)}</td>
            <td>
              <span class="auth-mono">{a.action}</span><br />
              <Badge tone={statusTone(a.outcome)}>{a.outcome}</Badge>
            </td>
            <td class="auth-mono">{a.actor_role}<br />{a.actor_user_id ?? "–"}</td>
            <td class="auth-mono">{a.target_type}:{a.target_id ?? "–"}<br />IP: {a.ip_masked ?? "–"}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
