<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useRoute } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useScan, type ScanMode } from "../composables/useScan";
import type { HiringRound } from "../types/models";

type Selection = { type: "folder"; path: string } | { type: "files"; paths: string[] };

const route = useRoute();
const hiringRoundId = Number(route.params.id);

const hiringRound = ref<HiringRound | null>(null);
const selection = ref<Selection | null>(null);
const pickError = ref<string | null>(null);
const scanMode = ref<ScanMode>("keyword");

const { scanning, error, summary, pickFolder, pickFiles, scanResumes, scanResumeFiles } =
  useScan();

onMounted(async () => {
  hiringRound.value = await invoke<HiringRound>("get_hiring_round", { id: hiringRoundId });
});

async function onPickFiles() {
  pickError.value = null;
  try {
    const picked = await pickFiles();
    if (picked && picked.length) selection.value = { type: "files", paths: picked };
  } catch (e) {
    pickError.value = String(e);
  }
}

async function onPickFolder() {
  pickError.value = null;
  try {
    const picked = await pickFolder();
    if (picked) selection.value = { type: "folder", path: picked };
  } catch (e) {
    pickError.value = String(e);
  }
}

async function onScan() {
  if (!selection.value) return;
  if (selection.value.type === "folder") {
    await scanResumes(hiringRoundId, selection.value.path, scanMode.value);
  } else {
    await scanResumeFiles(hiringRoundId, selection.value.paths, scanMode.value);
  }
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-header">
      <div>
        <h1>Scan Resumes</h1>
        <p v-if="hiringRound" class="page-subtitle">{{ hiringRound.title }}</p>
      </div>
    </div>

    <div class="card card-pad">
      <div class="field mode-field">
        Scan method
        <div class="mode-options">
          <button
            type="button"
            class="mode-option"
            :class="{ active: scanMode === 'keyword' }"
            @click="scanMode = 'keyword'"
          >
            <div class="mode-title">Quick Scan</div>
            <div class="mode-desc">
              Keyword match against required skills, plus a best-effort scan for years of experience. Free, instant, offline — less accurate than AI Scan.
            </div>
          </button>
          <button
            type="button"
            class="mode-option"
            :class="{ active: scanMode === 'ai' }"
            @click="scanMode = 'ai'"
          >
            <div class="mode-title">AI Scan</div>
            <div class="mode-desc">
              Claude reads each resume against your full criteria. Needs an API key, ~$0.01/resume.
            </div>
          </button>
        </div>
        <p v-if="scanMode === 'ai'" class="help-note">
          Need help integrating Claude AI? Contact
          <a href="mailto:me@jessonpaloma.com">me@jessonpaloma.com</a>.
        </p>
      </div>

      <div class="picker-buttons">
        <button type="button" class="btn btn-secondary" @click="onPickFiles">
          Select Resume File(s)
        </button>
        <button type="button" class="btn btn-secondary" @click="onPickFolder">
          Select a Folder
        </button>
      </div>

      <p v-if="selection?.type === 'folder'" class="selection muted">
        Folder: <span class="mono">{{ selection.path }}</span>
      </p>
      <p v-else-if="selection?.type === 'files'" class="selection muted">
        {{ selection.paths.length }} file(s) selected
      </p>

      <p v-if="pickError" class="error-text">{{ pickError }}</p>

      <button
        type="button"
        class="btn btn-primary scan-button"
        :disabled="!selection || scanning"
        @click="onScan"
      >
        {{ scanning ? "Scanning…" : `Scan Resumes (${scanMode === "ai" ? "AI" : "Quick"})` }}
      </button>
    </div>

    <p v-if="error" class="error-text">{{ error }}</p>

    <div v-if="summary" class="results">
      <div class="stat-row">
        <div class="stat">
          <div class="stat-value">{{ summary.total }}</div>
          <div class="stat-label">Scanned</div>
        </div>
        <div class="stat">
          <div class="stat-value" style="color: var(--color-success)">{{ summary.qualified }}</div>
          <div class="stat-label">Qualified</div>
        </div>
        <div class="stat">
          <div class="stat-value" style="color: var(--color-danger)">{{ summary.rejected }}</div>
          <div class="stat-label">Rejected</div>
        </div>
        <div class="stat">
          <div class="stat-value" style="color: var(--color-warning)">
            {{ summary.needs_review }}
          </div>
          <div class="stat-label">Needs Review</div>
        </div>
      </div>
      <router-link class="btn btn-primary view-candidates" :to="`/hiring-rounds/${hiringRoundId}/candidates`">
        View Candidates →
      </router-link>
    </div>

    <router-link to="/" class="back-link btn btn-ghost">← Back to Hiring Rounds</router-link>
  </div>
</template>

<style scoped>
.page-narrow {
  max-width: 720px;
}
.mode-field {
  margin-bottom: 1.25rem;
}
.mode-options {
  display: flex;
  gap: 0.75rem;
}
.mode-option {
  flex: 1;
  text-align: left;
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  padding: 0.75rem 0.9rem;
  cursor: pointer;
  transition: all 0.15s ease;
}
.mode-option:hover {
  background: var(--color-surface-alt);
}
.mode-option.active {
  border-color: var(--color-primary);
  background: var(--color-primary-soft);
}
.mode-title {
  font-weight: 650;
  font-size: 0.88rem;
  color: var(--color-text);
}
.mode-desc {
  font-size: 0.76rem;
  font-weight: 400;
  color: var(--color-text-muted);
  margin-top: 0.25rem;
  line-height: 1.35;
}
.help-note {
  font-size: 0.78rem;
  font-weight: 400;
  color: var(--color-text-muted);
  margin: 0.75rem 0 0;
}
.picker-buttons {
  display: flex;
  gap: 0.75rem;
}
.selection {
  margin-top: 0.9rem;
  font-size: 0.85rem;
}
.mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  word-break: break-all;
}
.scan-button {
  margin-top: 1.25rem;
  width: 100%;
}
.results {
  margin-top: 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
.view-candidates {
  align-self: flex-start;
}
.back-link {
  display: inline-flex;
  margin-top: 1.5rem;
}
</style>
