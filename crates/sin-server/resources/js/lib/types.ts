export interface LiveMacroStrip {
  pdrb_q1_yoy: string;
  pdrb_q1_adhb: string;
  pdrb_quarter_label?: string;
  tpt_2026: string;
  kemiskinan_2025: string;
  kemiskinan_year?: string;
  ipm_2026: string;
  doctor_badge: string;
  total_observations: string;
}

export interface RoleOption {
  id: string;
  label: string;
  short_label: string;
  tagline: string;
  audience_hint: string;
  primary_cta_label: string;
  primary_cta_href: string;
  article_count: number;
  event_count: number;
}

export interface ChartFigureData {
  id: string;
  title: string;
  subtitle: string;
  svg_html: string;
  source_citation: string;
  caveat: string | null;
}

export interface HomeRoleChart {
  roles_csv: string;
  show_in_overview: boolean;
  chart: ChartFigureData;
}

export interface EditorialCard {
  slug: string;
  title: string;
  short_title: string;
  wave: number;
  wave_label: string;
  audience: string;
  epistemic_mode: string;
  deadline_note: string;
  summary: string;
  featured: boolean;
  roles: string[];
  roles_csv: string;
  is_internal_team: boolean;
  feedback_count: number;
  reading_minutes: number;
}

export interface HomeCalendarSnippet {
  id: string;
  title: string;
  schedule_label: string;
  window_label: string;
  verification_label: string;
  needs_local_confirmation: boolean;
  roles: string[];
  primary_slug: string | null;
  primary_slug_label: string | null;
}

export interface LinkedInsightRef {
  slug: string;
  label: string;
}

export interface PublicCalendarItem {
  id: string;
  title: string;
  category: string;
  category_label: string;
  kind: string;
  schedule_label: string;
  window_bucket: string;
  window_label: string;
  verification: string;
  verification_label: string;
  needs_local_confirmation: boolean;
  owner_labels: string[];
  roles: string[];
  role_labels: string[];
  legal_basis: string[];
  related_insights: LinkedInsightRef[];
  notes: string;
}

export interface RoadmapItem {
  id: string;
  wave: string;
  executor_key: string;
  executor_human_label: string;
  status: string;
  on_demand: boolean;
  priority_tier: string;
  priority_group: string;
  is_ready: boolean;
  unmet_dependencies: string[];
  roles: string[];
  role_labels: string[];
  gate: string | null;
  title: string;
  description: string;
  next_actions: string[];
  related_url: string | null;
  related_label: string | null;
}

export interface TimelineItem {
  id: string;
  title: string;
  summary: string;
  source_kind: "calendar" | "human" | "hybrid" | "agent" | string;
  source_label: string;
  start_date: string | null;
  end_date: string | null;
  schedule_label: string;
  date_certainty: "resmi" | "estimasi" | "pending" | string;
  date_certainty_label: string;
  days_remaining: number | null;
  status: string;
  priority_tier: string;
  is_ready: boolean;
  needs_local_confirmation: boolean;
  roles: string[];
  role_labels: string[];
  labels: string[];
  legal_basis: string[];
  gate: string | null;
  unmet_dependencies: string[];
  next_actions: string[];
  related_url: string | null;
  related_label: string | null;
}

export interface TocItem {
  id: string;
  title: string;
}

export interface DeckSlide {
  index: number;
  total: number;
  kind: "cover" | "content" | "feedback" | string;
  kicker: string;
  title: string;
  body_html: string;
  speaker_note: string;
}

export interface LabeledOption {
  key: string;
  label: string;
  note: string;
}

export interface PortalTaxonomies {
  all_roles_label: string;
  roles: RoleOption[];
  role_labels: Record<string, string>;
  calendar_windows: LabeledOption[];
  calendar_categories: LabeledOption[];
  roadmap_executors: LabeledOption[];
  roadmap_tiers: LabeledOption[];
  timeline_sources: LabeledOption[];
  feedback_verdicts: LabeledOption[];
  feedback_reviewer_roles: LabeledOption[];
}

export interface ArticleSectionBlock {
  id: string;
  index: number;
  title: string;
  body_html: string;
  speaker_note: string;
}

export interface CompiledArticle {
  card: EditorialCard;
  source_path?: string;
  intro_html?: string;
  body_html: string;
  toc: TocItem[];
  charts: ChartFigureData[];
  sections?: ArticleSectionBlock[];
  slides: DeckSlide[];
  word_count: number;
}
