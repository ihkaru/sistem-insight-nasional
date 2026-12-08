<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import ArrowLeft from "lucide-svelte/icons/arrow-left";
  import BookOpen from "lucide-svelte/icons/book-open";
  import Check from "lucide-svelte/icons/check";
  import Copy from "lucide-svelte/icons/copy";
  import MessageSquarePlus from "lucide-svelte/icons/message-square-plus";
  import Presentation from "lucide-svelte/icons/presentation";
  import Printer from "lucide-svelte/icons/printer";
  import AppShell from "@/components/layout/AppShell.svelte";
  import ArticleBlockRenderer, {
    type UnifiedArticleSlide,
  } from "@/components/article/ArticleBlockRenderer.svelte";
  import ArticlePresenterStage from "@/components/article/ArticlePresenterStage.svelte";
  import { withViewTransition } from "@/lib/presentation-motion";
  import { copyShareUrl } from "@/lib/roles";
  import type { CompiledArticle, LiveMacroStrip } from "@/lib/types";

  interface Props {
    article: CompiledArticle;
    macro: LiveMacroStrip;
    initial_mode?: "article" | "paparan";
  }

  let { article, macro, initial_mode = "article" }: Props = $props();
  let mode = $state<"article" | "paparan">("article");
  let currentSlide = $state(0);
  let audienceOnly = $state(false);
  let copied = $state(false);

  /**
   * Single-Source Semantic Slides derived directly from the SAME article blocks
   * (Cover -> Live Charts -> Prose Sections -> Feedback) so Article UI & Paparan UI
   * always render identical verified components without separate deck templates.
   */
  const unifiedSlides = $derived.by((): UnifiedArticleSlide[] => {
    const sections = article.sections ?? [];
    const total = 1 + article.charts.length + sections.length + 1;
    const out: UnifiedArticleSlide[] = [
      {
        id: "cover",
        kind: "cover",
        index: 1,
        total,
        kicker: article.card.wave_label,
        title: article.card.title,
        speakerNote:
          article.slides[0]?.speaker_note ??
          `Buka paparan untuk ${article.card.audience}. Tekankan bahwa bahan ini terbuka untuk koreksi lapangan.`,
      },
    ];
    article.charts.forEach((chart, i) => {
      out.push({
        id: `chart-${chart.id}`,
        kind: "chart",
        index: 2 + i,
        total,
        kicker: `Visualisasi ${String(i + 1).padStart(2, "0")} · ${article.card.short_title}`,
        title: chart.title,
        speakerNote: `Paparkan grafik ${chart.title}: ${chart.subtitle}. Sumber: ${chart.source_citation}.`,
        chart,
      });
    });
    sections.forEach((section, i) => {
      out.push({
        id: `sec-${section.id}`,
        kind: "section",
        index: 2 + article.charts.length + i,
        total,
        kicker: `Bagian ${String(i + 1).padStart(2, "0")} · ${article.card.short_title}`,
        title: section.title,
        speakerNote: section.speaker_note,
        section,
      });
    });
    out.push({
      id: "feedback",
      kind: "feedback",
      index: total,
      total,
      kicker: "Konfirmasi & Masukan Lapangan",
      title: "Apakah Angka & Rekomendasi Ini Sudah Sesuai Kondisi Lapangan?",
      speakerNote:
        "Beri 2–3 menit bagi peserta rapat untuk mengirim koreksi angka atau kebutuhan indikator tambahan tanpa data pribadi individu.",
    });
    return out;
  });

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    const qMode = params.get("mode");
    audienceOnly = params.get("audiens") === "1";
    if (initial_mode === "paparan" || qMode === "paparan" || qMode === "deck") {
      mode = "paparan";
    }
    const hashIdx = Number.parseInt(window.location.hash.replace("#slide-", ""), 10);
    if (!Number.isNaN(hashIdx) && hashIdx >= 1 && hashIdx <= unifiedSlides.length) {
      currentSlide = hashIdx - 1;
    }
  });

  function syncUrl(nextMode: "article" | "paparan", slideIdx: number) {
    const base = `/insight/${article.card.slug}`;
    if (nextMode === "paparan") {
      const qs = audienceOnly ? "?mode=paparan&audiens=1" : "?mode=paparan";
      window.history.replaceState(null, "", `${base}${qs}#slide-${slideIdx + 1}`);
    } else {
      window.history.replaceState(null, "", base);
    }
  }

  function enterPresentation(slideIdx = currentSlide) {
    const clamped = Math.max(0, Math.min(unifiedSlides.length - 1, slideIdx));
    withViewTransition(() => {
      currentSlide = clamped;
      mode = "paparan";
    });
    syncUrl("paparan", clamped);
  }

  function exitToArticle(sectionId?: string) {
    withViewTransition(() => {
      mode = "article";
    });
    syncUrl("article", currentSlide);
    if (sectionId) {
      void tick().then(() => {
        document.getElementById(sectionId)?.scrollIntoView({ behavior: "smooth", block: "start" });
      });
    }
  }

  function onChangeSlide(idx: number) {
    currentSlide = idx;
    syncUrl("paparan", idx);
  }

  async function onCopy() {
    const ok = await copyShareUrl(window.location.href);
    if (ok) {
      copied = true;
      setTimeout(() => (copied = false), 1600);
    }
  }
</script>

<svelte:head>
  <title>
    {mode === "paparan"
      ? `Paparan · ${article.card.short_title} · Sistem Insight Nasional`
      : `${article.card.short_title} · Sistem Insight Nasional`}
  </title>
</svelte:head>

{#if mode === "paparan"}
  <ArticlePresenterStage
    {article}
    {macro}
    slides={unifiedSlides}
    current={currentSlide}
    {audienceOnly}
    onChangeIndex={onChangeSlide}
    onExitToArticle={exitToArticle}
  />
{:else}
  <AppShell title={`${article.card.short_title} · Sistem Insight Nasional`} activePath="/insight">
    <main class="container" in:fly={{ y: 8, duration: 200 }}>
      <div class="article-shell">
        <aside class="toc-desktop" aria-label="Daftar Isi">
          <div class="toc-title">Daftar Bagian</div>
          <ul class="toc-list">
            {#each article.toc as item, idx (item.id)}
              <li>
                <a href={`#${item.id}`}>{item.title}</a>
                <button
                  type="button"
                  class="toc-present-btn"
                  title={`Mulai paparan dari bagian "${item.title}"`}
                  onclick={() => enterPresentation(1 + article.charts.length + idx)}
                >
                  <Presentation size={12} />
                </button>
              </li>
            {/each}
            <li><a href="#konfirmasi"><strong>Konfirmasi &amp; Masukan</strong></a></li>
          </ul>
        </aside>

        <div>
          <nav aria-label="Breadcrumb" style="margin-bottom: 0.75rem">
            <Link href="/" style="display:inline-flex; align-items:center; gap:0.35rem; font-size:0.88rem">
              <ArrowLeft size={15} />
              <span>Semua Bahan Uji</span>
            </Link>
          </nav>

          <ArticleBlockRenderer slide={unifiedSlides[0]} {article} {macro} presentationMode={false} />

          <div class="article-toolbar" style="margin-top: 0.9rem; margin-bottom: 1.15rem">
            <div class="mode-segmented" role="group" aria-label="Pilih mode tampilan dokumen">
              <button type="button" class="mode-seg-btn is-active" aria-pressed="true">
                <BookOpen size={14} /><span>Mode Artikel</span>
              </button>
              <button type="button" class="mode-seg-btn" aria-pressed="false" onclick={() => enterPresentation(0)}>
                <Presentation size={14} /><span>Mode Paparan ({unifiedSlides.length} Slide)</span>
              </button>
            </div>
            <a href="#konfirmasi" class="btn btn-teal">
              <MessageSquarePlus size={15} /><span>Beri Masukan</span>
            </a>
            <button type="button" class="btn" onclick={onCopy}>
              {#if copied}<Check size={15} /><span>Tautan Tersalin</span>{:else}<Copy size={15} /><span>Salin Tautan</span>{/if}
            </button>
            <button type="button" class="btn btn-quiet" onclick={() => window.print()}>
              <Printer size={15} /><span>Cetak / PDF</span>
            </button>
          </div>

          {#if article.toc.length > 0}
            <details class="toc-mobile">
              <summary>Daftar Bagian ({article.toc.length})</summary>
              <ul class="toc-list" style="margin-top: 0.6rem">
                {#each article.toc as item (item.id)}
                  <li><a href={`#${item.id}`}>{item.title}</a></li>
                {/each}
                <li><a href="#konfirmasi"><strong>Konfirmasi &amp; Masukan</strong></a></li>
              </ul>
            </details>
          {/if}

          {#if article.intro_html}
            <div class="prose" style="margin-bottom: 1.1rem">{@html article.intro_html}</div>
          {/if}

          {#if article.charts.length > 0}
            <section class="chart-grid" aria-label="Visualisasi Data Artikel">
              {#each unifiedSlides.filter((s) => s.kind === "chart") as chartSlide (chartSlide.id)}
                <ArticleBlockRenderer slide={chartSlide} {article} {macro} presentationMode={false} />
              {/each}
            </section>
          {/if}

          <article>
            {#each unifiedSlides.filter((s) => s.kind === "section") as secSlide (secSlide.id)}
              <ArticleBlockRenderer slide={secSlide} {article} {macro} presentationMode={false} />
            {/each}
          </article>

          <ArticleBlockRenderer slide={unifiedSlides[unifiedSlides.length - 1]} {article} {macro} presentationMode={false} />
        </div>
      </div>
    </main>
  </AppShell>
{/if}

<style>
  .mode-segmented {
    display: inline-flex;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm, 6px);
    overflow: hidden;
    background: var(--bg-sheet);
  }
  .mode-seg-btn {
    display: inline-flex; align-items: center; gap: 0.38rem;
    padding: 0.45rem 0.85rem; border: 0; background: transparent;
    color: var(--ink-secondary); font-size: 0.85rem; font-weight: 600; cursor: pointer;
  }
  .mode-seg-btn.is-active {
    background: var(--accent-clay); color: #fff;
  }
  .toc-list li {
    display: flex; align-items: center; justify-content: space-between; gap: 0.3rem;
  }
  .toc-present-btn {
    border: 0; background: transparent; color: var(--ink-muted);
    padding: 0.15rem; cursor: pointer; border-radius: 4px; opacity: 0.65;
  }
  .toc-present-btn:hover { opacity: 1; color: var(--accent-clay); }
</style>
