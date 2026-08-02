<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { openPath } from "@tauri-apps/plugin-opener";
import { useCandidates } from "../composables/useCandidates";
import { usePagination } from "../composables/usePagination";
import Pagination from "../components/Pagination.vue";
import ConfirmDialog from "../components/ConfirmDialog.vue";
import type { Candidate, CandidateStatus, HiringRound } from "../types/models";

const route = useRoute();
const hiringRoundId = Number(route.params.id);

const hiringRound = ref<HiringRound | null>(null);
const { candidates, loading, error, fetchCandidates, deleteCandidate } = useCandidates();

const activeTab = ref<CandidateStatus>("qualified");

const filtered = computed(() =>
  candidates.value.filter((c) => c.status === activeTab.value)
);

const { page, pageCount, pageItems: pagedCandidates, total, pageSize, goToPage } = usePagination(
  filtered,
  10
);

watch(activeTab, () => goToPage(1));

const counts = computed(() => ({
  qualified: candidates.value.filter((c) => c.status === "qualified").length,
  rejected: candidates.value.filter((c) => c.status === "rejected").length,
  error: candidates.value.filter((c) => c.status === "error").length,
}));

onMounted(async () => {
  hiringRound.value = await invoke<HiringRound>("get_hiring_round", { id: hiringRoundId });
  await fetchCandidates(hiringRoundId);
});

const openError = ref<string | null>(null);

async function onOpenResume(filePath: string) {
  openError.value = null;
  try {
    await openPath(filePath);
  } catch (e) {
    openError.value = String(e);
  }
}

const pendingDelete = ref<Candidate | null>(null);
const deleting = ref(false);
const deleteError = ref<string | null>(null);

function onDelete(candidate: Candidate) {
  deleteError.value = null;
  pendingDelete.value = candidate;
}

function cancelDelete() {
  if (deleting.value) return;
  pendingDelete.value = null;
}

async function confirmDelete() {
  if (!pendingDelete.value) return;
  deleting.value = true;
  try {
    await deleteCandidate(pendingDelete.value.id);
    await fetchCandidates(hiringRoundId);
    pendingDelete.value = null;
  } catch (e) {
    deleteError.value = String(e);
  } finally {
    deleting.value = false;
  }
}
</script>

<template>
  <div class="page">
    <div class="page-header">
      <div>
        <h1>Candidates</h1>
        <p v-if="hiringRound" class="page-subtitle">{{ hiringRound.title }}</p>
      </div>
    </div>

    <nav class="tabs">
      <button class="tab" :class="{ active: activeTab === 'qualified' }" @click="activeTab = 'qualified'">
        Qualified <span class="count">{{ counts.qualified }}</span>
      </button>
      <button class="tab" :class="{ active: activeTab === 'rejected' }" @click="activeTab = 'rejected'">
        Rejected <span class="count">{{ counts.rejected }}</span>
      </button>
      <button class="tab" :class="{ active: activeTab === 'error' }" @click="activeTab = 'error'">
        Needs Review <span class="count">{{ counts.error }}</span>
      </button>
    </nav>

    <p v-if="loading" class="muted">Loading…</p>
    <p v-else-if="error" class="error-text">{{ error }}</p>

    <div v-else-if="filtered.length === 0" class="empty-state">
      <p>No candidates in this category yet.</p>
    </div>

    <div v-else class="table-wrap">
      <table>
        <thead>
          <tr>
            <th>Candidate</th>
            <th>Matched Skills</th>
            <th>Missing Skills</th>
            <th>Notes</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="c in pagedCandidates" :key="c.id">
            <td>
              <div class="filename">{{ c.name || c.source_filename }}</div>
              <div v-if="c.name" class="muted source-filename">{{ c.source_filename }}</div>
              <div v-if="c.years_experience != null" class="muted years">
                {{ c.years_experience }} yrs experience
              </div>
            </td>
            <td>
              <div class="skill-chips">
                <span v-for="skill in c.matched_skills" :key="skill" class="badge badge-success">
                  {{ skill }}
                </span>
                <span v-if="c.matched_skills.length === 0" class="muted">—</span>
              </div>
            </td>
            <td>
              <div class="skill-chips">
                <span v-for="skill in c.missing_skills" :key="skill" class="badge badge-danger">
                  {{ skill }}
                </span>
                <span v-if="c.missing_skills.length === 0" class="muted">—</span>
              </div>
            </td>
            <td>
              <span v-if="c.ai_rationale" class="rationale">{{ c.ai_rationale }}</span>
              <span v-else class="muted">—</span>
            </td>
            <td>
              <div class="row-actions">
                <button type="button" class="btn btn-secondary btn-sm" @click="onOpenResume(c.file_path)">
                  Open
                </button>
                <button type="button" class="btn btn-ghost btn-sm btn-danger" @click="onDelete(c)">
                  Delete
                </button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
      <Pagination
        :page="page"
        :page-count="pageCount"
        :total="total"
        :page-size="pageSize"
        @update:page="goToPage"
      />
    </div>

    <p v-if="openError" class="error-text">{{ openError }}</p>
    <p v-if="deleteError" class="error-text">{{ deleteError }}</p>

    <router-link to="/" class="back-link btn btn-ghost">← Back to Hiring Rounds</router-link>

    <ConfirmDialog
      :open="pendingDelete !== null"
      title="Delete candidate?"
      :message="`Delete '${pendingDelete?.name || pendingDelete?.source_filename}'? This also permanently deletes their stored resume copy on disk. This cannot be undone.`"
      confirm-text="Delete"
      danger
      :busy="deleting"
      @confirm="confirmDelete"
      @cancel="cancelDelete"
    />
  </div>
</template>

<style scoped>
.filename {
  font-weight: 600;
}
.source-filename,
.years {
  font-size: 0.78rem;
  margin-top: 0.2rem;
}
.skill-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  max-width: 220px;
}
.row-actions {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 0.35rem;
}
.btn-danger {
  color: var(--color-danger);
}
.btn-danger:hover:not(:disabled) {
  background: var(--color-danger-bg);
}
.rationale {
  font-size: 0.85rem;
  color: var(--color-text-muted);
  max-width: 280px;
  display: inline-block;
}
.back-link {
  display: inline-flex;
  margin-top: 1.5rem;
}
</style>
