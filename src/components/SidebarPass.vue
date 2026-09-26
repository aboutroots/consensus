<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import type { Participant, Pass } from "@/api/passes";
import PersonRow from "@/components/PersonRow.vue";
import SelectionPass from "@/components/SelectionPass.vue";
import { galleryLocation, sameView, viewFromRoute, type GalleryView } from "@/router/views";
import { useDecisionsStore } from "@/stores/decisions";
import { useLibraryStore } from "@/stores/library";

const props = defineProps<{ pass: Pass; expanded: boolean }>();
defineEmits<{ toggle: [] }>();

const library = useLibraryStore();
const decisions = useDecisionsStore();
const route = useRoute();
const router = useRouter();

const persons = computed(() => props.pass.participants.filter((p) => !p.isTogether));
const together = computed(() => props.pass.participants.find((p) => p.isTogether));
const isActivePass = computed(() => {
  const view = viewFromRoute(route);
  return view !== null && view.kind !== "negatives" && view.passId === props.pass.id;
});

function participantView(participant: Participant): GalleryView {
  return { kind: "participant", passId: props.pass.id, participantId: participant.id };
}
const resultsView = computed<GalleryView>(() => ({ kind: "results", passId: props.pass.id }));

function isActive(view: GalleryView) {
  return sameView(viewFromRoute(route), view);
}

/** "decided / total" for the Participant being viewed; other Participants' progress stays hidden. */
function progressOf(participant: Participant): string | undefined {
  if (!isActive(participantView(participant))) return undefined;
  return `${decisions.decidedCount(props.pass.id, participant.id)} / ${props.pass.photoCount}`;
}

function open(view: GalleryView) {
  router.push(galleryLocation(view));
}

const adding = ref(false);
const newName = ref("");
const error = ref<string | null>(null);
const nameInput = ref<HTMLInputElement>();

async function startAdding() {
  adding.value = true;
  error.value = null;
  await nextTick();
  nameInput.value?.focus();
}

function stopAdding() {
  adding.value = false;
  newName.value = "";
  error.value = null;
}

async function submitPerson() {
  try {
    const person = await library.addPerson(props.pass.id, newName.value);
    stopAdding();
    open(participantView(person));
  } catch (e) {
    error.value = String(e);
  }
}

const confirmingRemoval = ref<Participant | null>(null);

/** Deletes this Pass; if it was on screen, shows its Collection's Original Negatives instead. */
async function deletePass() {
  const collectionId = props.pass.collectionId;
  const wasShown = isActivePass.value;
  await library.deletePass(props.pass.id);
  if (wasShown) open({ kind: "negatives", collectionId });
}

async function removeConfirmed() {
  const person = confirmingRemoval.value;
  if (!person) return;
  const wasShown = isActive(participantView(person));
  await library.removePerson(person);
  confirmingRemoval.value = null;
  if (wasShown && together.value) open(participantView(together.value));
}
</script>

<template>
  <SelectionPass
    :title="pass.name"
    :status-label="pass.photoCount.toLocaleString()"
    :status-tone="isActivePass ? 'active' : 'draft'"
    :expanded="expanded"
    @toggle="$emit('toggle')"
    @delete="deletePass"
    @rename="library.renamePass(pass.id, $event)"
  >
    <template v-for="person in persons" :key="person.id">
      <div
        v-if="confirmingRemoval?.id === person.id"
        class="py-1 px-1.5 rounded-md bg-rejected-container/60 text-[14px] text-on-surface space-y-1"
      >
        <p>Remove {{ person.name }} and their decisions in this pass?</p>
        <div class="flex gap-2">
          <button class="text-secondary hover:underline" @click="removeConfirmed">Remove</button>
          <button class="text-outline hover:text-on-surface" @click="confirmingRemoval = null">Cancel</button>
        </div>
      </div>
      <PersonRow
        v-else
        :name="person.name"
        :active="isActive(participantView(person))"
        :count="progressOf(person)"
        @click="open(participantView(person))"
        @remove="confirmingRemoval = person"
      />
    </template>

    <form v-if="adding" class="px-1.5 py-1 space-y-1" @submit.prevent="submitPerson">
      <input
        ref="nameInput"
        v-model="newName"
        placeholder="Name"
        class="w-full bg-surface-container border border-outline-delicate rounded px-1.5 py-0.5 text-[14px] text-on-surface outline-none focus:border-primary-container/60"
        @keydown.esc="stopAdding"
        @blur="!newName && stopAdding()"
      />
      <p v-if="error" class="text-[13px] text-secondary">{{ error }}</p>
    </form>
    <button
      v-else
      class="w-full flex items-center gap-1.5 py-1 px-1.5 text-[14px] text-outline hover:text-primary-container hover:bg-surface-container-low rounded transition-colors text-left"
      @click="startAdding"
    >
      <span class="material-symbols-outlined text-[16px]">person_add</span>
      <span>+ Add Person</span>
    </button>

    <div class="h-[1px] bg-divider my-1" />

    <div
      v-if="together"
      class="flex items-center justify-between py-1 px-1.5 rounded-md cursor-pointer transition-colors hover:bg-surface-hover hover:text-on-surface"
      :class="isActive(participantView(together)) ? 'bg-selected text-on-surface' : 'text-on-surface-variant'"
      @click="open(participantView(together))"
    >
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[16px] text-tertiary">group_work</span>
        <span class="truncate font-normal">Together</span>
      </div>
      <span v-if="progressOf(together)" class="text-[13px] text-primary-container">{{ progressOf(together) }}</span>
    </div>
    <div
      class="flex items-center justify-between py-1 px-1.5 rounded-md cursor-pointer transition-colors hover:bg-surface-hover hover:text-on-surface"
      :class="isActive(resultsView) ? 'bg-selected text-on-surface' : 'text-on-surface-variant'"
      @click="open(resultsView)"
    >
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[16px] text-primary-container">flaky</span>
        <span class="truncate font-normal">Results</span>
      </div>
    </div>
  </SelectionPass>
</template>
