<script setup lang="ts">
withDefaults(
  defineProps<{
    src: string;
    alt: string;
    number: number;
    state: "keep" | "maybe" | "reject" | "pending";
    active?: boolean;
    format?: string;
  }>(),
  { active: false, format: "RAW" },
);

defineEmits<{
  select: [];
}>();

const dotClasses: Record<string, string> = {
  keep: "bg-primary-container",
  maybe: "bg-tertiary",
  reject: "bg-reject",
  pending: "bg-pending",
};

const dotTitles: Record<string, string> = {
  keep: "Keep",
  maybe: "Maybe",
  reject: "Marked Reject",
  pending: "Pending triage",
};
</script>

<template>
  <div
    v-if="active"
    class="relative h-full rounded-lg overflow-hidden cursor-default bg-thumb-bg ring-2 ring-primary-container shadow-lg shadow-primary-container/10 scale-105 z-10"
  >
    <img :src="src" :alt="alt" class="w-full h-full object-cover" />
    <div class="absolute inset-0 bg-primary-container/10" />
    <div class="absolute top-1 left-1 flex items-center gap-0.5">
      <span class="w-2 h-2 rounded-full" :class="dotClasses[state]" />
    </div>
    <span class="absolute top-0 right-0 bg-primary-container text-on-primary text-[9px] px-1.5 py-0.2 rounded-bl font-semibold">{{ number }}</span>
    <div class="absolute bottom-0 inset-x-0 bg-main/90 px-1.5 py-0.5 flex justify-between items-center">
      <span class="text-[8px] text-primary-container uppercase font-bold tracking-wider">ACTIVE</span>
      <span class="text-[8px] text-on-surface-variant">{{ format }}</span>
    </div>
  </div>
  <div
    v-else
    class="relative h-full rounded-lg overflow-hidden cursor-pointer group bg-thumb-bg border border-transparent hover:border-thumb-hover-border transition-all"
    @click="$emit('select')"
  >
    <img :src="src" :alt="alt" class="w-full h-full object-cover opacity-60 group-hover:opacity-100 transition-opacity" />
    <div class="absolute top-1 left-1 w-2 h-2 rounded-full shadow-sm" :class="dotClasses[state]" :title="dotTitles[state]" />
    <span class="absolute bottom-0.5 right-1 text-[9px] text-on-surface/80 font-body">#{{ number }}</span>
  </div>
</template>
