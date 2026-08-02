<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useSettings } from "../composables/useSettings";

const { configured, loading, saving, error, refreshStatus, saveApiKey } = useSettings();

const apiKeyInput = ref("");
const saved = ref(false);

onMounted(refreshStatus);

async function onSave() {
  if (!apiKeyInput.value.trim()) return;
  saved.value = false;
  await saveApiKey(apiKeyInput.value.trim());
  if (!error.value) {
    apiKeyInput.value = "";
    saved.value = true;
  }
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-header">
      <div>
        <h1>Settings</h1>
        <p class="page-subtitle">Connect your Anthropic API key to enable AI-powered screening.</p>
      </div>
    </div>

    <div class="card card-pad">
      <div class="status-row">
        <span v-if="loading" class="badge badge-muted">Checking…</span>
        <span v-else-if="configured" class="badge badge-success">API key configured</span>
        <span v-else class="badge badge-warning">No API key set</span>
      </div>

      <label class="field key-field">
        Anthropic API key
        <span class="field-hint">
          Get one at
          <a href="https://console.anthropic.com/settings/keys" target="_blank" rel="noopener">
            console.anthropic.com
          </a>. Stored locally on this machine only.
        </span>
        <input v-model="apiKeyInput" type="password" placeholder="sk-ant-…" autocomplete="off" />
      </label>

      <p v-if="error" class="error-text">{{ error }}</p>
      <p v-if="saved" class="saved-text">Saved.</p>

      <button type="button" class="btn btn-primary" :disabled="!apiKeyInput.trim() || saving" @click="onSave">
        {{ saving ? "Saving…" : "Save API Key" }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.page-narrow {
  max-width: 640px;
}
.status-row {
  margin-bottom: 1.25rem;
}
.key-field {
  margin-bottom: 1rem;
}
.saved-text {
  color: var(--color-success);
  font-size: 0.85rem;
}
</style>
