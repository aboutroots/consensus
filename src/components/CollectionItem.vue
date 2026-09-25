<script setup lang="ts">
import { nextTick, ref } from "vue";

const props = withDefaults(
  defineProps<{
    name: string;
    expanded?: boolean;
    count?: string | number;
  }>(),
  { expanded: false, count: undefined },
);

const emit = defineEmits<{
  /** Show or hide the Collection's contents. */
  toggle: [];
  /** Open the Collection. */
  select: [];
  rename: [name: string];
  /** Emitted only after the user confirmed. */
  delete: [];
}>();

const renaming = ref(false);
const draft = ref("");
const nameInput = ref<HTMLInputElement>();
const confirmingDelete = ref(false);

async function startRenaming() {
  draft.value = props.name;
  renaming.value = true;
  await nextTick();
  nameInput.value?.select();
}

function finishRenaming() {
  if (!renaming.value) return;
  renaming.value = false;
  if (draft.value.trim() && draft.value.trim() !== props.name) emit("rename", draft.value);
}
</script>

<template>
  <div class="space-y-1" :class="{ 'pt-1': !expanded }">
    <div
      class="flex items-center justify-between py-1.5 px-2 rounded-lg cursor-pointer group transition-colors hover:bg-surface-container-low"
      :class="expanded ? 'text-on-surface' : 'text-on-surface-variant hover:text-on-surface'"
      @click="emit('select')"
    >
      <div class="flex items-center gap-1.5 truncate min-w-0 flex-1">
        <button
          class="material-symbols-outlined text-[17px] hover:text-on-surface"
          :class="expanded ? 'text-on-surface-variant' : 'text-outline'"
          :title="expanded ? 'Collapse' : 'Expand'"
          @click.stop="emit('toggle')"
        >
          {{ expanded ? "expand_more" : "chevron_right" }}
        </button>
        <span
          class="material-symbols-outlined text-[18px]"
          :class="expanded ? 'text-tertiary' : 'text-outline'"
        >{{ expanded ? "folder_open" : "folder" }}</span>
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
        <span v-else class="truncate" :class="expanded ? 'font-medium' : 'font-normal'">{{ name }}</span>
      </div>
      <div v-if="!renaming" class="flex items-center gap-1 shrink-0 h-5">
        <span v-if="count !== undefined" class="text-[14px] text-outline font-normal group-hover:hidden">{{ count }}</span>
        <button
          class="hidden group-hover:flex text-outline hover:text-on-surface w-5 h-5 items-center justify-center"
          title="Rename collection"
          @click.stop="startRenaming"
        >
          <span class="material-symbols-outlined text-[14px] leading-none">edit</span>
        </button>
        <button
          class="hidden group-hover:flex text-outline hover:text-secondary w-5 h-5 items-center justify-center"
          title="Delete collection"
          @click.stop="confirmingDelete = true"
        >
          <span class="material-symbols-outlined text-[14px] leading-none">delete</span>
        </button>
      </div>
    </div>
    <div
      v-if="confirmingDelete"
      class="mx-2 py-1 px-1.5 rounded-md bg-rejected-container/60 text-[14px] text-on-surface space-y-1"
    >
      <p>Delete “{{ name }}” with its passes and decisions? The photo files stay on disk.</p>
      <div class="flex gap-2">
        <button class="text-secondary hover:underline" @click="confirmingDelete = false; emit('delete')">Delete</button>
        <button class="text-outline hover:text-on-surface" @click="confirmingDelete = false">Cancel</button>
      </div>
    </div>
    <div v-if="expanded" class="ml-3 pl-2.5 border-l border-outline-delicate space-y-2">
      <slot />
    </div>
  </div>
</template>
