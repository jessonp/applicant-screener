export interface HiringRound {
  id: number;
  title: string;
  criteria_text: string;
  required_skills: string[];
  min_years_experience: number | null;
  created_at: string;
  candidate_count: number;
}

export type CandidateStatus = "qualified" | "rejected" | "error";

export interface Candidate {
  id: number;
  hiring_round_id: number;
  name: string | null;
  source_filename: string;
  file_path: string;
  status: CandidateStatus;
  matched_skills: string[];
  missing_skills: string[];
  years_experience: number | null;
  ai_rationale: string | null;
  scanned_at: string;
}

export interface ScanSummary {
  total: number;
  qualified: number;
  rejected: number;
  needs_review: number;
}
