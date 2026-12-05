/**
 * Vertical Slice: opd-release-gate (PH-0036C)
 * Deterministic OPD Data Release Readiness Gate (Kartu Data, Label Keandalan A/B/C,
 * Daftar Pertanyaan Sulit, dan Kebijakan Revisi) untuk mitigasi RISK-17 & bukti EPSS.
 */

export type ReliabilityGrade = "A" | "B" | "C";

export type ReleaseDecision =
  | "SIAP_RILIS"
  | "RILIS_DENGAN_CATATAN"
  | "TUNDA_PERBAIKI";

export type CheckSeverity = "blocker" | "warning" | "info";

export interface ReleaseCheckFinding {
  id: string;
  rule: string;
  gsbpmPhase: string;
  epssCode: string;
  passed: boolean;
  severity: CheckSeverity;
  message: string;
  affectedCount: number;
}

export interface SurveyReliabilityAssessment {
  rsePct: number | null;
  estimateValue: number | null;
  ciLowerRaw: number | null;
  ciUpperRaw: number | null;
  ciLowerDisplay: string | null;
  ciUpperDisplay: string | null;
  estimateDisplayRule: string;
  grade: ReliabilityGrade;
  note: string;
}

export interface DifficultQuestion {
  question: string;
  defensibleAnswer: string;
  evidenceBasis: string;
}

export interface RevisionPolicy {
  releaseStatus: "provisional" | "final" | "audited";
  versioningRule: string;
  correctionWindow: string;
  disclosureRule: string;
}

export interface ReleaseGateInput {
  opdName: string;
  datasetTitle: string;
  sourceFileName: string;
  refArea: string;
  dataYear: number | null;
  referenceYear: number;
  releaseStatus: "provisional" | "final" | "audited";
  isSurveyData: boolean;
  rsePct?: number | null;
  estimateValue?: number | null;
  ciLower?: number | null;
  ciUpper?: number | null;
  csvText: string;
}

export interface ReleaseGateReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0036C";
  opdName: string;
  datasetTitle: string;
  sourceFileName: string;
  refArea: string;
  dataYear: number | null;
  referenceYear: number;
  decision: ReleaseDecision;
  reliabilityGrade: ReliabilityGrade;
  gradeExplanation: string;
  rowStats: {
    totalRawRows: number;
    validDataRows: number;
    ghostEmptyRows: number;
    headerColumns: string[];
    delimiter: string;
    phantomTrailingColumns: number;
  };
  surveyReliability: SurveyReliabilityAssessment | null;
  checks: ReleaseCheckFinding[];
  epssEvidenceCodes: string[];
  difficultQuestions: DifficultQuestion[];
  revisionPolicy: RevisionPolicy;
}
