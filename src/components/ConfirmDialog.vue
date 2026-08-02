<script setup lang="ts">
defineProps<{
  open: boolean;
  title: string;
  message: string;
  confirmText?: string;
  cancelText?: string;
  danger?: boolean;
  busy?: boolean;
}>();

defineEmits<{
  confirm: [];
  cancel: [];
}>();
</script>

<template>
  <Teleport to="body">
    <div v-if="open" class="dialog-backdrop" @click.self="!busy && $emit('cancel')">
      <div class="dialog-card" role="alertdialog" aria-modal="true">
        <h2>{{ title }}</h2>
        <p class="dialog-message">{{ message }}</p>
        <div class="dialog-actions">
          <button type="button" class="btn btn-secondary" :disabled="busy" @click="$emit('cancel')">
            {{ cancelText ?? "Cancel" }}
          </button>
          <button
            type="button"
            class="btn"
            :class="danger ? 'btn-danger-solid' : 'btn-primary'"
            :disabled="busy"
            @click="$emit('confirm')"
          >
            {{ busy ? "Working…" : (confirmText ?? "Confirm") }}
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.dialog-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(10, 10, 12, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
  padding: 1rem;
}
.dialog-card {
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  box-shadow: var(--shadow-md);
  max-width: 420px;
  width: 100%;
  padding: 1.5rem;
  text-align: left;
}
.dialog-card h2 {
  margin: 0 0 0.6rem;
}
.dialog-message {
  font-size: 0.88rem;
  color: var(--color-text-muted);
  line-height: 1.5;
  margin: 0 0 1.5rem;
}
.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.75rem;
}
.btn-danger-solid {
  background: var(--color-danger);
  color: #ffffff;
  border: none;
}
.btn-danger-solid:hover:not(:disabled) {
  filter: brightness(1.1);
}
</style>
