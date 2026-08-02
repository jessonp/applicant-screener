import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Candidate } from "../types/models";

export function useCandidates() {
  const candidates = ref<Candidate[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  async function fetchCandidates(hiringRoundId: number) {
    loading.value = true;
    error.value = null;
    try {
      candidates.value = await invoke<Candidate[]>("list_candidates", {
        hiring_round_id: hiringRoundId,
      });
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  }

  async function deleteCandidate(id: number): Promise<void> {
    await invoke("delete_candidate", { id });
  }

  return { candidates, loading, error, fetchCandidates, deleteCandidate };
}
