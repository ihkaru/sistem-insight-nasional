<script lang="ts">
  import { onMount } from "svelte";
  import { router } from "@inertiajs/svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import type { PolicyBriefReport, PolicyDeckSlide } from "@/lib/policy-types";

  interface Props {
    brief: PolicyBriefReport;
  }

  interface PolicyStageSlide {
    id: string;
    kind: "policy";
    kicker: string;
    title: string;
    speakerNote: string;
    raw: PolicyDeckSlide;
  }

  let { brief }: Props = $props();
  let current = $state(0);
  let audienceOnly = $state(false);

  const totalMinutes = $derived(brief.slides.reduce((acc, s) => acc + s.duration_min, 0));
  const slides = $derived<PolicyStageSlide[]>(
    brief.slides.map((s) => ({
      id: s.id,
      kind: "policy",
      kicker: s.kicker,
      title: s.title,
      speakerNote: s.speaker_notes.join(" · "),
      raw: s,
    }))
  );

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get("audiens") === "1") audienceOnly = true;
    const hashIdx = Number.parseInt(window.location.hash.replace("#slide-", ""), 10);
    if (!Number.isNaN(hashIdx) && hashIdx >= 1 && hashIdx <= slides.length) {
      current = hashIdx - 1;
    }
  });
</script>

<svelte:head>
  <title>Paparan {totalMinutes} Menit Kebijakan Kesejahteraan · {brief.ref_area_name}</title>
</svelte:head>

<PresentationStageShell
  channelId="kebijakan-15m"
  deckTitle={`Paparan 5 Kebijakan · ${totalMinutes} Menit`}
  exitLabel="Ringkasan Kebijakan"
  audiencePath="/kebijakan/paparan"
  {slides}
  {current}
  {audienceOnly}
  wideStage={true}
  onChangeIndex={(idx) => {
    current = idx;
    if (typeof window !== "undefined") {
      window.history.replaceState(window.history.state, "", `#slide-${idx + 1}`);
    }
  }}
  onExit={() => router.visit("/kebijakan")}
>
  {#snippet renderSlide(item)}
    {@const s = item.raw}
    <article class="policy-deck-stage">
      <div class="policy-deck-metric">
        <div style="display:flex; gap:0.4rem; flex-wrap:wrap">
          <Badge tone="neutral">{s.section}</Badge>
          <Badge tone="warn">~{s.duration_min} menit</Badge>
        </div>
        <div class="policy-deck-bignum">{s.big_number}</div>
        <p style="margin:0; font-size:0.9rem; color:var(--ink-secondary); line-height:1.42">
          {s.big_number_label}
        </p>
        <div style="margin-top:0.35rem; font-size:0.8rem; font-weight:700; color:var(--brand-teal)">
          {s.owner_line}
        </div>
      </div>

      <div style="display:flex; flex-direction:column; gap:0.6rem; min-width:0">
        <span class="kicker">{s.kicker}</span>
        <h1 style="margin:0; font-family:var(--font-serif); font-size:clamp(1.32rem, 2.3vw, 1.9rem); line-height:1.2">
          {s.title}
        </h1>
        <p style="margin:0; font-size:0.96rem; line-height:1.5; color:var(--ink-primary)">
          {s.takeaway}
        </p>
        <ul style="margin:0.15rem 0 0; padding-left:1.15rem; display:flex; flex-direction:column; gap:0.38rem; font-size:0.9rem; line-height:1.46">
          {#each s.bullets as bullet (bullet)}
            <li>{bullet}</li>
          {/each}
        </ul>
        <footer class="data-source-footer" style="margin-top:0.3rem">
          <strong>Sumber:</strong> {s.source_citation}
        </footer>
      </div>
    </article>
  {/snippet}
</PresentationStageShell>
