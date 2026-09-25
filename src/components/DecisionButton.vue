<script setup lang="ts">
withDefaults(
  defineProps<{
    label: string;
    hotkey: string;
    variant?: "keep" | "reject";
    /** Whether the shown Photo currently has this verdict; the button is then filled. */
    active?: boolean;
    title?: string;
  }>(),
  { variant: "keep", active: false, title: undefined },
);

defineEmits<{
  click: [];
}>();
</script>

<template>
  <button
    class="group relative flex items-center gap-2 h-9 px-4 rounded-xl border transition-all active:scale-95"
    :class="
      variant === 'keep'
        ? active
          ? 'bg-primary-container hover:bg-primary border-primary/50 shadow-md shadow-primary-container/15 text-on-primary'
          : 'bg-reject-bg border-reject-border text-on-surface-variant hover:border-primary-container/60 hover:text-primary'
        : active
          ? 'bg-reject border-reject-border-hover shadow-md shadow-reject/20 text-background'
          : 'bg-reject-bg border-reject-border text-on-surface-variant hover:border-reject-border-hover hover:text-reject-text-hover'
    "
    :title="title"
    @click="$emit('click')"
  >
    <span
      class="w-4 h-4 rounded-full flex items-center justify-center"
      :class="active ? 'bg-background/25' : 'bg-surface-container-high'"
    >
      <span class="material-symbols-outlined text-[14px]">{{ variant === "keep" ? "check" : "close" }}</span>
    </span>
    <span class="font-serif-display text-[18px] tracking-normal" :class="active ? 'font-medium' : 'font-normal'">{{ label }}</span>
    <kbd
      class="text-[13px] px-1.5 py-0.5 rounded-md font-body"
      :class="active ? 'bg-background/20' : 'bg-surface-container-low text-outline'"
    >{{ hotkey }}</kbd>
  </button>
</template>
