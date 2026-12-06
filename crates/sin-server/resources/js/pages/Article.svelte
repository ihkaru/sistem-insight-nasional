<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import ArrowLeft from "lucide-svelte/icons/arrow-left";
  import Presentation from "lucide-svelte/icons/presentation";
  import MessageSquarePlus from "lucide-svelte/icons/message-square-plus";
  import Copy from "lucide-svelte/icons/copy";
  import Check from "lucide-svelte/icons/check";
  import Printer from "lucide-svelte/icons/printer";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ChartFigure from "@/components/ui/ChartFigure.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
  import { copyShareUrl } from "@/lib/roles";
  import type { CompiledArticle, LiveMacroStrip } from "@/lib/types";

  interface Props {
    article: CompiledArticle;
    macro: LiveMacroStrip;
  }

  let { article, macro }: Props = $props();
  let copied = $state(false);

  async function onCopy() {
    const ok = await copyShareUrl(window.location.href);
    if (ok) {
      copied = true;
      setTimeout(() => { copied = false; }, 1600);
    }
  }
</script>

<AppShell title={`${article.card.short_title} · Sistem Insight Nasional`} activePath="/insight">
  <main class="container" in:fly={{ y: 8, duration: 200 }}>
    <div class="article-shell">
      <aside class="toc-desktop" aria-label="Daftar Isi">
        <div class="toc-title">Daftar Bagian</div>
        <ul class="toc-list">
          {#each article.toc as item (item.id)}
            <li><a href={`#${item.id}`}>{item.title}</a></li>
          {/each}
          <li><a href="#konfirmasi"><strong>Konfirmasi &amp; Masukan</strong></a></li>
        </ul>
      </aside>

      <div>
        <nav aria-label="Breadcrumb" style="margin-bottom: 0.75rem;">
          <Link href="/" style="display:inline-flex; align-items:center; gap:0.35rem; font-size:0.88rem;">
            <ArrowLeft size={15} />
            <span>Semua Bahan Uji</span>
          </Link>
        </nav>

        <header class="article-header">
          <div class="card-meta">
            <Badge tone="warn">{article.card.epistemic_mode}</Badge>
            <Badge tone="ok">{macro.doctor_badge}</Badge>
            <Badge tone="neutral">{article.card.reading_minutes} menit baca · {article.slides.length} slide</Badge>
          </div>
          <h1>{article.card.title}</h1>
          <div class="card-audience">
            Audiens: <strong>{article.card.audience}</strong> · Tenggat: <strong>{article.card.deadline_note}</strong>
          </div>

          <div class="honesty-strip">
            <strong>Catatan Kejujuran Data:</strong> Bahan ini disusun dari data resmi terverifikasi dan belum menggantikan publikasi atau keputusan resmi sebelum dikonfirmasi BPS &amp; OPD terkait. Pola tren disajikan secara deskriptif tanpa mengklaim hubungan sebab-akibat.
          </div>

          <div class="article-toolbar">
            <Link href={`/insight/${article.card.slug}/deck`} class="btn btn-primary">
              <Presentation size={15} />
              <span>Paparkan (Mode Slide)</span>
            </Link>
            <a href="#konfirmasi" class="btn btn-teal">
              <MessageSquarePlus size={15} />
              <span>Beri Konfirmasi / Masukan</span>
            </a>
            <button type="button" class="btn" onclick={onCopy}>
              {#if copied}<Check size={15} /><span>Tautan Tersalin</span>{:else}<Copy size={15} /><span>Salin Tautan</span>{/if}
            </button>
            <button type="button" class="btn btn-quiet" onclick={() => window.print()}>
              <Printer size={15} />
              <span>Cetak / PDF</span>
            </button>
          </div>
        </header>

        {#if article.toc.length > 0}
          <details class="toc-mobile">
            <summary>Daftar Bagian ({article.toc.length})</summary>
            <ul class="toc-list" style="margin-top: 0.6rem;">
              {#each article.toc as item (item.id)}
                <li><a href={`#${item.id}`}>{item.title}</a></li>
              {/each}
              <li><a href="#konfirmasi"><strong>Konfirmasi &amp; Masukan</strong></a></li>
            </ul>
          </details>
        {/if}

        {#if article.charts.length > 0}
          <section class="chart-grid" aria-label="Visualisasi Data Artikel">
            {#each article.charts as chart (chart.id)}
              <ChartFigure {chart} />
            {/each}
          </section>
        {/if}

        <article class="prose">
          {@html article.body_html}
        </article>

        <FeedbackForm
          slug={article.card.slug}
          surface="article"
          feedbackCount={article.card.feedback_count}
          expertGuide={article.card.wave === 4}
        />
      </div>
    </div>
  </main>
</AppShell>
