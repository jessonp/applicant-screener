<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useHiringRounds } from "../composables/useHiringRounds";
import type { HiringRound } from "../types/models";

const route = useRoute();
const router = useRouter();
const { createHiringRound, updateHiringRound } = useHiringRounds();

const editId = route.params.id ? Number(route.params.id) : null;
const isEdit = editId !== null;

const title = ref("");
const criteriaText = ref("");
const skillsInput = ref("");
const minYears = ref<number | null>(null);
const submitting = ref(false);
const error = ref<string | null>(null);
const loading = ref(isEdit);

onMounted(async () => {
  if (editId === null) return;
  try {
    const round = await invoke<HiringRound>("get_hiring_round", { id: editId });
    title.value = round.title;
    criteriaText.value = round.criteria_text;
    skillsInput.value = round.required_skills.join(", ");
    minYears.value = round.min_years_experience;
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
});

async function onSubmit() {
  if (!title.value.trim() || !criteriaText.value.trim()) {
    error.value = "Title and criteria are required.";
    return;
  }

  submitting.value = true;
  error.value = null;
  try {
    const required_skills = skillsInput.value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

    const input = {
      title: title.value.trim(),
      criteria_text: criteriaText.value.trim(),
      required_skills,
      min_years_experience: minYears.value,
    };

    if (editId !== null) {
      await updateHiringRound(editId, input);
    } else {
      await createHiringRound(input);
    }

    router.push("/");
  } catch (e) {
    error.value = String(e);
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-header">
      <div>
        <h1>{{ isEdit ? "Edit Hiring Round" : "New Hiring Round" }}</h1>
        <p class="page-subtitle">Define who you're hiring for and what qualifies a candidate.</p>
      </div>
    </div>

    <p v-if="loading" class="muted">Loading…</p>

    <form v-else class="card card-pad form" @submit.prevent="onSubmit">
      <label class="field">
        Title
        <input v-model="title" type="text" placeholder="e.g. Registered Nurse, Sales Manager, Web Developer" />
      </label>

      <label class="field">
        Qualification criteria
        <span class="field-hint">Describe the role in your own words — this guides the screening.</span>
        <textarea
          v-model="criteriaText"
          rows="4"
          placeholder="e.g. Looking for a candidate with strong customer service experience and at least 3 years in a similar role"
        ></textarea>
      </label>

      <label class="field">
        Required skills
        <span class="field-hint">Comma-separated keywords.</span>
        <input v-model="skillsInput" type="text" placeholder="e.g. Excel, CPR Certified, Project Management" />
      </label>

      <label class="field">
        Minimum years of experience
        <input v-model.number="minYears" type="number" min="0" step="0.5" placeholder="e.g. 4" />
      </label>

      <p v-if="error" class="error-text">{{ error }}</p>

      <div class="actions">
        <router-link class="btn btn-ghost" to="/">Cancel</router-link>
        <button type="submit" class="btn btn-primary" :disabled="submitting">
          {{ submitting ? "Saving…" : isEdit ? "Save Changes" : "Create Hiring Round" }}
        </button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.page-narrow {
  max-width: 680px;
}
.form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}
.actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.75rem;
  margin-top: 0.5rem;
}
</style>
