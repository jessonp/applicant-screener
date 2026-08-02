import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { HiringRound } from "../types/models";

export interface CreateHiringRoundInput {
  title: string;
  criteria_text: string;
  required_skills: string[];
  min_years_experience: number | null;
}

export function useHiringRounds() {
  const hiringRounds = ref<HiringRound[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  async function fetchHiringRounds() {
    loading.value = true;
    error.value = null;
    try {
      hiringRounds.value = await invoke<HiringRound[]>("list_hiring_rounds");
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  }

  async function createHiringRound(
    input: CreateHiringRoundInput
  ): Promise<HiringRound> {
    return invoke<HiringRound>(
      "create_hiring_round",
      input as unknown as Record<string, unknown>
    );
  }

  async function updateHiringRound(
    id: number,
    input: CreateHiringRoundInput
  ): Promise<HiringRound> {
    return invoke<HiringRound>(
      "update_hiring_round",
      { id, ...input } as unknown as Record<string, unknown>
    );
  }

  async function deleteHiringRound(id: number): Promise<void> {
    await invoke("delete_hiring_round", { id });
  }

  return {
    hiringRounds,
    loading,
    error,
    fetchHiringRounds,
    createHiringRound,
    updateHiringRound,
    deleteHiringRound,
  };
}
