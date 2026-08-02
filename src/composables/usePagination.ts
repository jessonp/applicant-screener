import { computed, ref, watch, type Ref } from "vue";

export function usePagination<T>(items: Ref<T[]>, pageSize = 10) {
  const page = ref(1);

  const total = computed(() => items.value.length);
  const pageCount = computed(() => Math.max(1, Math.ceil(total.value / pageSize)));

  const pageItems = computed(() => {
    const start = (page.value - 1) * pageSize;
    return items.value.slice(start, start + pageSize);
  });

  watch(pageCount, (count) => {
    if (page.value > count) page.value = count;
  });

  function goToPage(n: number) {
    page.value = Math.min(Math.max(1, n), pageCount.value);
  }

  return { page, pageCount, pageItems, total, pageSize, goToPage };
}
