<script setup lang="ts">
import { nextTick, ref } from "vue";

const props = withDefaults(
  defineProps<{
    title: string;
    statusLabel: string;
    statusTone?: "active" | "draft";
    expanded?: boolean;
  }>(),
  { statusTone: "draft", expanded: false },
);

const emit = defineEmits<{
  toggle: [];
  rename: [name: string];
  /** Emitted only after the user confirmed. */
  delete: [];
}>();

const confirmingDelete = ref(false);
const renaming = ref(false);
const draft = ref("");
const nameInput = ref<HTMLInputElement>();

async function startRenaming() {
  draft.value = props.title;
  renaming.value = true;
  await nextTick();
  nameInput.value?.select();
}

function finishRenaming() {
  if (!renaming.value) return;
  renaming.value = false;
  if (draft.value.trim() && draft.value.trim() !== props.title) emit("rename", draft.value);
}
</script>

<template>
  <div
    class="rounded-lg p-1.5 space-y-1"
    :class="
      expanded
        ? 'bg-surface-container-low border border-surface-container-high shadow-sm'
        : 'border border-panel-border hover:bg-surface-container-low transition-colors'
    "
  >
    <div
      class="group/header flex items-center justify-between px-1 py-0.5 cursor-pointer"
      :class="expanded ? 'text-on-surface' : 'text-on-surface-variant'"
      @click="emit('toggle')"
    >
      <div class="flex items-center gap-1.5 truncate min-w-0 flex-1">
        <span
          class="material-symbols-outlined text-[16px]"
          :class="expanded ? 'text-primary-container' : 'text-outline'"
        >{{ expanded ? "expand_more" : "chevron_right" }}</span>
        <span class="material-symbols-outlined text-[17px]" :class="expanded ? 'text-primary-container' : 'text-outline'">tune</span>
        <input
          v-if="renaming"
          ref="nameInput"
          v-model="draft"
          class="min-w-0 flex-1 bg-surface-container border border-outline-delicate rounded px-1 text-[16px] text-on-surface outline-none focus:border-primary-container/60"
          @click.stop
          @keydown.enter="finishRenaming"
          @keydown.esc="renaming = false"
          @blur="finishRenaming"
        />
        <span
          v-else
          class="truncate text-[16px]"
          :class="expanded ? 'font-medium' : 'font-normal'"
          title="Double-click to rename"
          @dblclick.stop="startRenaming"
        >{{ title }}</span>
      </div>
      <div v-if="!renaming" class="flex items-center gap-1 h-5 shrink-0">
        <button
          class="hidden group-hover/header:flex text-outline hover:text-on-surface w-5 h-5 items-center justify-center"
          title="Rename pass"
          @click.stop="startRenaming"
        >
          <span class="material-symbols-outlined text-[14px] leading-none">edit</span>
        </button>
        <button
          class="hidden group-hover/header:flex text-outline hover:text-secondary w-5 h-5 items-center justify-center"
          title="Delete pass"
          @click.stop="confirmingDelete = true"
        >
          <span class="material-symbols-outlined text-[14px] leading-none">delete</span>
        </button>
        <span
          v-if="expanded"
          class="text-[12px] text-primary-container bg-primary-container/15 px-1.5 py-0.5 rounded-full font-medium border border-primary-container/20"
        >{{ statusLabel }}</span>
        <span v-else class="text-[13px] text-outline font-normal">{{ statusLabel }}</span>
      </div>
    </div>
    <div
      v-if="confirmingDelete"
      class="py-1 px-1.5 rounded-md bg-rejected-container/60 text-[14px] text-on-surface space-y-1"
    >
      <p>Delete “{{ title }}” with its people and decisions?</p>
      <div class="flex gap-2">
        <button class="text-secondary hover:underline" @click="confirmingDelete = false; emit('delete')">Delete</button>
        <button class="text-outline hover:text-on-surface" @click="confirmingDelete = false">Cancel</button>
      </div>
    </div>
    <div v-if="expanded" class="ml-3 pl-2 border-l border-outline-delicate space-y-0.5">
      <slot />
    </div>
  </div>
</template>
