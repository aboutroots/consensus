<script setup lang="ts">
defineEmits<{
  minimize: [];
  maximize: [];
  close: [];
}>();
</script>

<template>
  <div class="flex items-center gap-space-md">
    <div
      class="w-6 h-6 rounded-full bg-primary-container/20 border border-primary-container/40 flex items-center justify-center text-primary"
    >
      <span class="material-symbols-outlined text-[13px]">person</span>
    </div>
    <div class="flex items-center gap-1 text-on-surface-variant">
      <button
        class="w-6 h-6 flex items-center justify-center hover:bg-surface-container hover:text-on-surface transition-colors rounded-full"
        @click="$emit('minimize')"
      >
        <span class="material-symbols-outlined text-[13px]">remove</span>
      </button>
      <button
        class="w-6 h-6 flex items-center justify-center hover:bg-surface-container hover:text-on-surface transition-colors rounded-full"
        @click="$emit('maximize')"
      >
        <span class="material-symbols-outlined text-[13px]">crop_square</span>
      </button>
      <button
        class="w-6 h-6 flex items-center justify-center hover:bg-secondary-container/60 hover:text-on-secondary-container transition-colors rounded-full"
        @click="$emit('close')"
      >
        <span class="material-symbols-outlined text-[13px]">close</span>
      </button>
    </div>
  </div>
</template>
