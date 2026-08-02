<script setup lang="ts">
const props = defineProps<{
  page: number;
  pageCount: number;
  total: number;
  pageSize: number;
}>();

const emit = defineEmits<{
  "update:page": [number];
}>();

function go(n: number) {
  if (n < 1 || n > props.pageCount) return;
  emit("update:page", n);
}
</script>

<template>
  <div v-if="total > 0" class="pagination">
    <span class="pagination-info">
      Showing {{ (page - 1) * pageSize + 1 }}–{{ Math.min(page * pageSize, total) }} of {{ total }}
    </span>
    <div class="pagination-controls">
      <button type="button" class="btn btn-secondary btn-sm" :disabled="page <= 1" @click="go(page - 1)">
        ← Prev
      </button>
      <span class="pagination-page">Page {{ page }} of {{ pageCount }}</span>
      <button
        type="button"
        class="btn btn-secondary btn-sm"
        :disabled="page >= pageCount"
        @click="go(page + 1)"
      >
        Next →
      </button>
    </div>
  </div>
</template>

<style scoped>
.pagination {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  border-top: 1px solid var(--color-border);
  background: var(--color-surface-alt);
  font-size: 0.8rem;
  color: var(--color-text-muted);
}
.pagination-controls {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}
.pagination-page {
  font-weight: 550;
  color: var(--color-text);
}
</style>
