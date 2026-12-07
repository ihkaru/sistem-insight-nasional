<script lang="ts">
  import BookOpen from "lucide-svelte/icons/book-open";
  import type { PlainGlossaryItem } from "@/lib/policy-types";

  interface Props {
    items: PlainGlossaryItem[];
  }

  let { items }: Props = $props();
</script>

<details class="welfare-panel" style="margin-top: 1.1rem">
  <summary style="cursor: pointer; font-weight: 700; font-size: 0.96rem; display: flex; align-items: center; gap: 0.45rem">
    <BookOpen size={16} style="color: var(--brand-teal)" />
    <span>Kamus Bahasa Warga: Arti Istilah Statistik yang Dipakai di Portal ({items.length} istilah)</span>
  </summary>
  <p style="margin: 0.45rem 0 0; font-size: 0.86rem; color: var(--ink-muted)">
    Klik ini bila menemui istilah teknis pada rapat atau dokumen BPS agar seluruh peserta rapat berbicara dengan arti yang sama.
  </p>
  <div class="policy-glossary-grid">
    {#each items as item (item.term)}
      <div class="policy-glossary-item">
        <strong style="color: var(--brand-teal)">{item.term}</strong>
        <p style="margin: 0.3rem 0; line-height: 1.45; color: var(--ink-primary)">{item.plain_meaning}</p>
        <p style="margin: 0; font-size: 0.8rem; color: var(--ink-muted)">
          <strong>Di Mempawah:</strong> {item.mempawah_example}
        </p>
      </div>
    {/each}
  </div>
</details>
