import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { ScanSummary } from "../types/models";

export type ScanMode = "keyword" | "ai";

export function useScan() {
  const scanning = ref(false);
  const error = ref<string | null>(null);
  const summary = ref<ScanSummary | null>(null);

  async function pickFolder(): Promise<string | null> {
    return invoke<string | null>("pick_resume_folder");
  }

  async function pickFiles(): Promise<string[] | null> {
    return invoke<string[] | null>("pick_resume_files");
  }

  async function scanResumes(hiringRoundId: number, folderPath: string, scanMode: ScanMode) {
    scanning.value = true;
    error.value = null;
    summary.value = null;
    try {
      summary.value = await invoke<ScanSummary>("scan_resumes", {
        hiring_round_id: hiringRoundId,
        folder_path: folderPath,
        scan_mode: scanMode,
      });
    } catch (e) {
      error.value = String(e);
    } finally {
      scanning.value = false;
    }
  }

  async function scanResumeFiles(hiringRoundId: number, filePaths: string[], scanMode: ScanMode) {
    scanning.value = true;
    error.value = null;
    summary.value = null;
    try {
      summary.value = await invoke<ScanSummary>("scan_resume_files", {
        hiring_round_id: hiringRoundId,
        file_paths: filePaths,
        scan_mode: scanMode,
      });
    } catch (e) {
      error.value = String(e);
    } finally {
      scanning.value = false;
    }
  }

  return { scanning, error, summary, pickFolder, pickFiles, scanResumes, scanResumeFiles };
}
