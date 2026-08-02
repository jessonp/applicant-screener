<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useHiringRounds } from "../composables/useHiringRounds";
import { usePagination } from "../composables/usePagination";
import ConfirmDialog from "../components/ConfirmDialog.vue";
import Pagination from "../components/Pagination.vue";
import type { HiringRound } from "../types/models";

const { hiringRounds, loading, error, fetchHiringRounds, deleteHiringRound } = useHiringRounds();

onMounted(fetchHiringRounds);

const { page, pageCount, pageItems: pagedRounds, total, pageSize, goToPage } = usePagination(
  hiringRounds,
  8
);

function formatDate(value: string) {
  return new Date(value).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

const pendingDelete = ref<HiringRound | null>(null);
const deleting = ref(false);
const deleteError = ref<string | null>(null);

function onDelete(round: HiringRound) {
  deleteError.value = null;
  pendingDelete.value = round;
}

function cancelDelete() {
  if (deleting.value) return;
  pendingDelete.value = null;
}

async function confirmDelete() {
  if (!pendingDelete.value) return;
  deleting.value = true;
  try {
    await deleteHiringRound(pendingDelete.value.id);
    await fetchHiringRounds();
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
        <h1>Hiring Rounds</h1>
        <p class="page-subtitle">Create a round, scan applicant resumes, review who qualifies.</p>
      </div>
      <router-link class="btn btn-primary" to="/hiring-rounds/new">+ New Hiring Round</router-link>
    </div>

    <p v-if="loading" class="muted">Loading…</p>
    <p v-else-if="error" class="error-text">{{ error }}</p>

    <div v-else-if="hiringRounds.length === 0" class="empty-state">
      <p>No hiring rounds yet.</p>
      <router-link class="btn btn-primary" to="/hiring-rounds/new">Create your first hiring round</router-link>
    </div>

    <template v-else>
      <p v-if="deleteError" class="error-text">{{ deleteError }}</p>

      <div class="table-wrap">
        <table>
        <thead>
          <tr>
            <th>Title</th>
            <th>Required Skills</th>
            <th>Min. Experience</th>
            <th>Participants</th>
            <th>Created</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="round in pagedRounds" :key="round.id">
            <td>
              <div class="round-title">{{ round.title }}</div>
              <div class="round-criteria muted">{{ round.criteria_text }}</div>
            </td>
            <td>
              <div class="skill-chips">
                <span v-for="skill in round.required_skills" :key="skill" class="badge badge-muted">
                  {{ skill }}
                </span>
                <span v-if="round.required_skills.length === 0" class="muted">—</span>
              </div>
            </td>
            <td>
              <span v-if="round.min_years_experience != null">
                {{ round.min_years_experience }} yrs
              </span>
              <span v-else class="muted">—</span>
            </td>
            <td>
              <span v-if="round.candidate_count > 0" class="badge badge-muted">
                {{ round.candidate_count }}
              </span>
              <span v-else class="muted">0</span>
            </td>
            <td class="muted">{{ formatDate(round.created_at) }}</td>
            <td>
              <div class="row-actions">
                <router-link class="btn btn-secondary btn-sm" :to="`/hiring-rounds/${round.id}/scan`">
                  Scan Resumes
                </router-link>
                <router-link class="btn btn-ghost btn-sm" :to="`/hiring-rounds/${round.id}/candidates`">
                  View Candidates
                </router-link>
                <router-link class="btn btn-ghost btn-sm" :to="`/hiring-rounds/${round.id}/edit`">
                  Edit
                </router-link>
                <button type="button" class="btn btn-ghost btn-sm btn-danger" @click="onDelete(round)">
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
    </template>

    <ConfirmDialog
      :open="pendingDelete !== null"
      title="Delete hiring round?"
      :message="`Delete '${pendingDelete?.title}'? This also permanently deletes its stored resume copies (Qualified/Rejected/Needs Review) on disk. This cannot be undone.`"
      confirm-text="Delete"
      danger
      :busy="deleting"
      @confirm="confirmDelete"
      @cancel="cancelDelete"
    />
  </div>
</template>

<style scoped>
.round-title {
  font-weight: 600;
}
.round-criteria {
  font-size: 0.8rem;
  margin-top: 0.2rem;
  max-width: 320px;
}
.skill-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  max-width: 220px;
}
.row-actions {
  display: grid;
  grid-template-columns: repeat(2, max-content);
  gap: 0.35rem 0.5rem;
  justify-content: end;
}
.row-actions .btn {
  justify-content: flex-end;
}
.btn-danger {
  color: var(--color-danger);
}
.btn-danger:hover:not(:disabled) {
  background: var(--color-danger-bg);
}
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1rem;
}
</style>
