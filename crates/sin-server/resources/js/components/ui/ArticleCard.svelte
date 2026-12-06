<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import BookOpen from "lucide-svelte/icons/book-open";
  import Presentation from "lucide-svelte/icons/presentation";
  import Badge from "./Badge.svelte";
  import type { EditorialCard } from "@/lib/types";

  interface Props {
    item: EditorialCard;
  }

  let { item }: Props = $props();
  const badgeTone = $derived(item.wave === 1 || item.is_internal_team ? "warn" : item.wave === 3 ? "ok" : "neutral");
  const primaryLabel = $derived(item.wave === 4 ? "Buka & Isi Masukan Pakar" : "Baca Artikel");
</script>

<article class="editorial-card" class:is-featured={item.featured}>
  <div>
    <div class="card-meta">
      <Badge tone={badgeTone}>{item.wave === 2 && !item.is_internal_team ? item.epistemic_mode : item.deadline_note}</Badge>
      {#if item.feedback_count > 0}
        <Badge tone="ok">{item.feedback_count} masukan</Badge>
      {/if}
    </div>
    <h3><Link href={`/insight/${item.slug}`}>{item.short_title}</Link></h3>
    <p class="card-summary">{item.summary}</p>
    <div class="card-audience">{item.audience} · {item.reading_minutes} mnt baca</div>
  </div>
  <div class="card-actions">
    <Link href={`/insight/${item.slug}`} class="btn btn-teal btn-compact">
      <BookOpen size={14} />
      <span>{primaryLabel}</span>
    </Link>
    <Link href={`/insight/${item.slug}/deck`} class="btn btn-compact">
      <Presentation size={14} />
      <span>Mode Paparan</span>
    </Link>
  </div>
</article>
