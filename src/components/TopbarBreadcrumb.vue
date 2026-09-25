<script setup lang="ts">
defineProps<{
  icon?: string;
  crumbs: string[];
}>();
</script>

<template>
  <div class="flex items-center gap-1.5 text-on-surface-variant text-[13px] truncate font-normal">
    <span v-if="icon" class="material-symbols-outlined text-[14px] text-primary-container/80">{{ icon }}</span>
    <template v-for="(crumb, index) in crumbs" :key="crumb">
      <span
        :class="{
          'text-crumb-accent': index === 0,
          'text-on-surface-variant': index > 0 && index < crumbs.length - 1,
          'text-on-surface font-normal': index === crumbs.length - 1,
        }"
      >{{ crumb }}</span>
      <span v-if="index < crumbs.length - 1" class="text-outline/50">/</span>
    </template>
  </div>
</template>
