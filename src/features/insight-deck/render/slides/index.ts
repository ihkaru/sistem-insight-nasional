import type { SlideDefinition } from "../types.ts";
import { bpkadKpi } from "./bpkad-kpi.ts";
import { bpkadQuality } from "./bpkad-quality.ts";
import { closing } from "./closing.ts";
import { cover } from "./cover.ts";
import { dpmptsp } from "./dpmptsp.ts";
import { epss } from "./epss.ts";
import { formalWork } from "./formal-work.ts";
import { layers } from "./layers.ts";
import { messagesSlide } from "./messages.ts";
import { ranking } from "./ranking.ts";
import { roadmap } from "./roadmap.ts";
import { statusBoard } from "./status-board.ts";
import { tptReadings } from "./tpt-readings.ts";
import { tptTimeline } from "./tpt-timeline.ts";

/** Deck order. Adjacent slides use different layouts. */
export const SLIDES: SlideDefinition[] = [
  cover,
  statusBoard,
  ranking,
  tptTimeline,
  tptReadings,
  formalWork,
  messagesSlide,
  bpkadKpi,
  bpkadQuality,
  dpmptsp,
  layers,
  epss,
  roadmap,
  closing,
];
