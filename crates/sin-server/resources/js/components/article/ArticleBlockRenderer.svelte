<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";
  import ChartFigure from "@/components/ui/ChartFigure.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
  import type {
    ArticleSectionBlock,
    ChartFigureData,
    CompiledArticle,
    LiveMacroStrip,
  } from "@/lib/types";

  export type UnifiedArticleSlide =
    | { id: string; kind: "cover"; index: number; total: number; kicker: string; title: string; speakerNote: string }
    | { id: string; kind: "chart"; index: number; total: number; kicker: string; title: string; speakerNote: string; chart: ChartFigureData }
    | { id: string; kind: "section"; index: number; total: number; kicker: string; title: string; speakerNote: string; section: ArticleSectionBlock }
    | { id: string; kind: "feedback"; index: number; total: number; kicker: string; title: string; speakerNote: string };

  interface Props {
    slide: UnifiedArticleSlide;
    article: CompiledArticle;
    macro: LiveMacroStrip;
    presentationMode?: boolean;
  }

  let { slide, article, macro, presentationMode = false }: Props = $props();
</script>

{#if slide.kind === "cover"}
  <header class="article-header unified-block" class:is-presenting={presentationMode}>
    <div class="card-meta">
      <Badge tone="warn">{article.card.epistemic_mode}</Badge>
      <Badge tone="ok">{macro.doctor_badge}</Badge>
      <Badge tone="neutral">{article.card.reading_minutes} menit baca · {slide.total} bagian paparan</Badge>
    </div>
    <h1 style="view-transition-name: unified-article-title">{article.card.title}</h1>
    {#if presentationMode && article.card.summary}
      <p class="deck-lead">{article.card.summary}</p>
    {/if}
    <div class="card-audience">
      Audiens: <strong>{article.card.audience}</strong> · Tenggat: <strong>{article.card.deadline_note}</strong>
    </div>
    <div class="honesty-strip">
      <strong>Catatan Kejujuran Data:</strong> Bahan ini disusun dari data resmi terverifikasi dan belum menggantikan publikasi atau keputusan resmi sebelum dikonfirmasi BPS &amp; OPD terkait. Pola tren disajikan secara deskriptif tanpa mengklaim hubungan sebab-akibat.
    </div>
    {#if article.intro_html && presentationMode}
      <div class="prose" style="margin-top: 0.75rem">{@html article.intro_html}</div>
    {/if}
  </header>
{:else if slide.kind === "chart"}
  <div class="unified-block unified-chart-block" class:is-presenting={presentationMode}>
    {#if presentationMode}
      <div class="deck-kicker">{slide.kicker}</div>
    {/if}
    <ChartFigure chart={slide.chart} />
  </div>
{:else if slide.kind === "section"}
  <section id={presentationMode ? undefined : slide.section.id} class="unified-block unified-section-block" class:is-presenting={presentationMode}>
    {#if presentationMode}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.section.title}</h2>
    {:else}
      <h2 class="unified-sec-h2">{slide.section.title}</h2>
    {/if}
    <div class="prose">
      {@html slide.section.body_html}
    </div>
  </section>
{:else}
  <section id={presentationMode ? undefined : "konfirmasi"} class="unified-block" class:is-presenting={presentationMode}>
    {#if presentationMode}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
    {/if}
    <FeedbackForm
      slug={article.card.slug}
      surface={presentationMode ? "deck" : "article"}
      feedbackCount={article.card.feedback_count}
      expertGuide={article.card.wave === 4}
      heading={presentationMode ? "Kirim Masukan Langsung dari Paparan" : undefined}
    />
  </section>
{/if}

<style>
  .unified-block.is-presenting {
    width: 100%;
  }
  .unified-sec-h2 {
    font-family: var(--font-serif);
    font-size: clamp(1.32rem, 2.2vw, 1.65rem);
    margin: 1.85rem 0 0.75rem;
    padding-bottom: 0.35rem;
    border-bottom: 1px solid var(--border-rule);
    line-height: 1.25;
  }
  .unified-block.is-presenting :global(.chart-figure) {
    max-width: 960px;
    margin: 0 auto;
  }
  .unified-block.is-presenting .prose {
    font-size: clamp(0.98rem, 1.38vw, 1.12rem);
    line-height: 1.66;
  }
</style>
