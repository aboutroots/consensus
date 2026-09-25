<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    /** Progress text such as "12 / 170"; hidden when absent. */
    count?: string;
    active?: boolean;
  }>(),
  { count: undefined, active: false },
);

defineEmits<{
  remove: [];
}>();
</script>

<template>
  <div
    class="group flex items-center justify-between py-1 px-1.5 rounded-md cursor-pointer transition-colors"
    :class="
      active
        ? 'bg-surface-container text-on-surface border border-primary-container/30'
        : 'text-on-surface-variant hover:bg-surface-hover hover:text-on-surface'
    "
  >
    <div class="flex items-center gap-1.5 truncate">
      <span
        class="w-2 h-2 rounded-full"
        :class="active ? 'bg-primary-container shadow-[0_0_6px_rgba(142,168,157,0.6)]' : 'bg-outline'"
      />
      <span class="truncate" :class="active ? 'font-medium' : 'font-normal'">{{ name }}</span>
    </div>
    <div class="flex items-center gap-1.5 h-4">
      <span v-if="count" class="text-[11px] group-hover:hidden" :class="active ? 'text-primary-container' : 'text-outline'">{{ count }}</span>
      <button
        class="hidden group-hover:flex items-center justify-center text-outline hover:text-secondary transition-colors w-4 h-4 rounded hover:bg-rejected-container"
        :title="`Remove ${name} from this pass`"
        @click.stop="$emit('remove')"
      >
        <span class="material-symbols-outlined text-[12px] leading-none">delete</span>
      </button>
    </div>
  </div>
</template>
