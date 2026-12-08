<script lang="ts">
  import ArticleBlockRenderer, {
    type UnifiedArticleSlide,
  } from "@/components/article/ArticleBlockRenderer.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import type { CompiledArticle, LiveMacroStrip } from "@/lib/types";

  interface Props {
    article: CompiledArticle;
    macro: LiveMacroStrip;
    slides: UnifiedArticleSlide[];
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExitToArticle: (sectionId?: string) => void;
  }

  let {
    article,
    macro,
    slides,
    current,
    audienceOnly = false,
    onChangeIndex,
    onExitToArticle,
  }: Props = $props();
</script>

<PresentationStageShell
  channelId={article.card.slug}
  deckTitle={article.card.short_title}
  exitLabel="Mode Artikel"
  audiencePath={`/insight/${article.card.slug}`}
  {slides}
  {current}
  {audienceOnly}
  {onChangeIndex}
  onExit={(active) => onExitToArticle(active?.kind === "section" ? active.section.id : undefined)}
>
  {#snippet renderSlide(slide)}
    <ArticleBlockRenderer {slide} {article} {macro} presentationMode={true} />
  {/snippet}
</PresentationStageShell>
