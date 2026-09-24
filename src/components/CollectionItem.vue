<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    expanded?: boolean;
    badge?: string;
    count?: string | number;
  }>(),
  { expanded: false, badge: undefined, count: undefined },
);

defineEmits<{ select: [] }>();
</script>

<template>
  <div class="space-y-1" :class="{ 'pt-1': !expanded }">
    <div
      class="flex items-center justify-between py-1.5 px-2 rounded-lg cursor-pointer group transition-colors hover:bg-surface-container-low"
      @click="$emit('select')"
      :class="expanded ? 'text-on-surface' : 'text-on-surface-variant hover:text-on-surface'"
    >
      <div class="flex items-center gap-1.5 truncate">
        <span
          class="material-symbols-outlined text-[14px]"
          :class="expanded ? 'text-on-surface-variant' : 'text-outline'"
        >{{ expanded ? "expand_more" : "chevron_right" }}</span>
        <span
          class="material-symbols-outlined text-[15px]"
          :class="expanded ? 'text-tertiary' : 'text-outline'"
        >{{ expanded ? "folder_open" : "folder" }}</span>
        <span class="truncate" :class="expanded ? 'font-medium' : 'font-light'">{{ name }}</span>
      </div>
      <span
        v-if="badge"
        class="text-[10px] px-1.5 py-0.5 rounded bg-surface-container text-outline font-light border border-outline-delicate"
      >{{ badge }}</span>
      <span v-else-if="count !== undefined" class="text-[11px] text-outline font-light">{{ count }}</span>
    </div>
    <div v-if="expanded" class="ml-3 pl-2.5 border-l border-outline-delicate space-y-2">
      <slot />
    </div>
  </div>
</template>
