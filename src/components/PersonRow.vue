<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    dotColor: "primary" | "secondary";
    /** Progress display, e.g. "84 / 100" for the active selection, or a plain total like "100". */
    count: string;
    selected?: boolean;
  }>(),
  { selected: false },
);

defineEmits<{
  remove: [];
}>();
</script>

<template>
  <div
    v-if="selected"
    class="flex items-center justify-between py-1 px-1.5 rounded-md bg-surface-container text-on-surface cursor-pointer border border-primary-container/30"
  >
    <div class="flex items-center gap-1.5 truncate">
      <span class="w-2 h-2 rounded-full bg-primary-container shadow-[0_0_6px_rgba(142,168,157,0.6)]" />
      <span class="truncate font-medium">{{ name }}</span>
    </div>
    <div class="flex items-center gap-1.5">
      <span class="text-[10px] text-primary-container font-normal">{{ count }}</span>
    </div>
  </div>
  <div
    v-else
    class="group flex items-center justify-between py-1 px-1.5 rounded-md text-on-surface-variant hover:bg-surface-hover hover:text-on-surface cursor-pointer transition-colors"
  >
    <div class="flex items-center gap-1.5 truncate">
      <span
        class="w-2 h-2 rounded-full"
        :class="dotColor === 'primary' ? 'bg-primary-container' : 'bg-secondary'"
      />
      <span class="truncate font-light">{{ name }}</span>
    </div>
    <div class="flex items-center gap-1.5">
      <span class="text-[10px] text-outline group-hover:hidden">{{ count }}</span>
      <button
        class="hidden group-hover:flex items-center justify-center text-outline hover:text-secondary transition-colors p-0.5 rounded hover:bg-rejected-container"
        :title="`Remove ${name} from this pass`"
        @click="$emit('remove')"
      >
        <span class="material-symbols-outlined text-[13px]">delete</span>
      </button>
    </div>
  </div>
</template>
