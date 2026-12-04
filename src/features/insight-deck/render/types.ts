import type { DeckModel } from "../analyze/model.ts";

export interface CalendarEvent {
  id: string;
  title: string;
  kind: string;
  date?: string;
  year?: number;
  rule?: { freq: string; month: number; week?: number; end_of_month?: boolean };
  verification: string;
  notes?: string;
}

export interface CalendarFile {
  last_verified: string;
  events: CalendarEvent[];
}

export interface SlideContext {
  model: DeckModel;
  calendar: CalendarFile | null;
  /** 1-based position of the slide in the deck. */
  position: number;
  total: number;
}

export interface SpeakerNote {
  id: string;
  title: string;
  section: string;
  minutes: number;
  purpose: string;
  talk: string[];
  transition: string;
}

export type SlideLayout = `S${string}`;

export interface SlideDefinition {
  id: string;
  layout: SlideLayout;
  render: (ctx: SlideContext) => string;
}

/** Everything the renderer needs. The renderer itself performs no I/O. */
export interface DeckInputs {
  model: DeckModel;
  calendar: CalendarFile | null;
  template: string;
}
