<script setup lang="ts">
withDefaults(defineProps<{ label?: string }>(), { label: "Consensus" });
</script>

<template>
  <span
    class="text-tertiary text-[10px] uppercase font-body tracking-wider hidden sm:inline-block ml-0.5 font-medium flex items-center gap-0.5"
  >
    <span class="text-tertiary text-[11px]">✦</span> {{ label }}
  </span>
</template>
