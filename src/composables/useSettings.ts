import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

export function useSettings() {
  const configured = ref(false);
  const loading = ref(false);
  const saving = ref(false);
  const error = ref<string | null>(null);

  async function refreshStatus() {
    loading.value = true;
    error.value = null;
    try {
      configured.value = await invoke<boolean>("get_api_key_status");
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  }

  async function saveApiKey(apiKey: string) {
    saving.value = true;
    error.value = null;
    try {
      await invoke("save_api_key", { api_key: apiKey });
      await refreshStatus();
    } catch (e) {
      error.value = String(e);
    } finally {
      saving.value = false;
    }
  }

  return { configured, loading, saving, error, refreshStatus, saveApiKey };
}
