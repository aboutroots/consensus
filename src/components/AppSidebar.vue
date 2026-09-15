<script setup lang="ts">
import CollectionItem from "@/components/CollectionItem.vue";
import PersonRow from "@/components/PersonRow.vue";
import SelectionPass from "@/components/SelectionPass.vue";

const activePass = {
  title: "Pass 1 — First Cull",
  statusLabel: "In Progress",
};

const people = [
  { name: "Micha", dotColor: "primary" as const, count: "84 / 100", selected: true },
  { name: "Edytka", dotColor: "secondary" as const, count: "100", selected: false },
];

const draftPass = {
  title: "Pass 2 — Fine Selection",
  statusLabel: "Draft",
};

const otherCollections = [{ name: "Kyoto Autumn 2025", count: 620 }];

function removePerson(name: string) {
  console.debug(`Remove ${name} from Pass 1`);
}
</script>

<template>
  <aside
    class="fixed left-0 top-9 bottom-0 bg-panel border-r border-outline-delicate flex flex-col z-40 w-72"
  >
    <div
      class="h-8 px-space-md flex items-center justify-between border-b border-panel-border text-on-surface-variant"
    >
      <div class="flex items-center gap-1.5">
        <span class="material-symbols-outlined text-[14px] text-primary-container">folder_supervised</span>
        <span class="text-[11px] uppercase tracking-widest text-outline font-medium">Collections</span>
      </div>
      <button class="flex items-center text-outline hover:text-on-surface transition-colors" title="Collapse all">
        <span class="material-symbols-outlined text-[14px]">unfold_less</span>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2 text-[12px] space-y-3">
      <CollectionItem name="Finland 2026" expanded badge="Active">
        <div
          class="flex items-center justify-between py-1 px-2 rounded-md text-on-surface-variant hover:bg-surface-container-low hover:text-on-surface cursor-pointer transition-colors"
        >
          <div class="flex items-center gap-1.5 truncate">
            <span class="material-symbols-outlined text-[14px] text-outline">photo_library</span>
            <span class="truncate font-light">Original Negatives</span>
          </div>
          <span class="text-[11px] text-outline font-light">1,000</span>
        </div>

        <div class="space-y-1.5">
          <SelectionPass v-bind="activePass" status-tone="active" expanded>
            <PersonRow
              v-for="person in people"
              :key="person.name"
              :name="person.name"
              :dot-color="person.dotColor"
              :count="person.count"
              :selected="person.selected"
              @remove="removePerson(person.name)"
            />
            <button
              class="w-full flex items-center gap-1.5 py-1 px-1.5 text-[11px] text-outline hover:text-primary-container hover:bg-surface-container-low rounded transition-colors text-left"
            >
              <span class="material-symbols-outlined text-[13px]">person_add</span>
              <span>+ Add Person</span>
            </button>
            <div class="h-[1px] bg-divider my-1" />
            <div
              class="flex items-center justify-between py-1 px-1.5 rounded-md text-on-surface-variant hover:bg-surface-hover hover:text-on-surface cursor-pointer transition-colors"
            >
              <div class="flex items-center gap-1.5 truncate">
                <span class="material-symbols-outlined text-[13px] text-tertiary">group_work</span>
                <span class="truncate font-light">Together</span>
              </div>
              <span class="text-[9px] uppercase tracking-wider text-outline">Review</span>
            </div>
            <div
              class="flex items-center justify-between py-1 px-1.5 rounded-md text-on-surface-variant hover:bg-surface-hover hover:text-on-surface cursor-pointer transition-colors"
            >
              <div class="flex items-center gap-1.5 truncate">
                <span class="material-symbols-outlined text-[13px] text-primary-container">flaky</span>
                <span class="truncate font-light">Results</span>
              </div>
              <span class="text-[9px] uppercase tracking-wider text-outline">Reveal</span>
            </div>
          </SelectionPass>

          <SelectionPass v-bind="draftPass" />
        </div>

        <button
          class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-lowest hover:bg-surface-container border border-dashed border-outline-delicate hover:border-primary-container/40 rounded-lg text-on-surface-variant hover:text-on-surface text-[11px] transition-colors"
        >
          <span class="material-symbols-outlined text-[13px] text-primary-container">add_circle</span>
          <span>+ Add Selection Pass</span>
        </button>
      </CollectionItem>

      <CollectionItem
        v-for="collection in otherCollections"
        :key="collection.name"
        :name="collection.name"
        :count="collection.count"
      />
    </div>

    <div class="p-2 border-t border-panel-border bg-panel flex flex-col gap-1.5">
      <button
        class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[11px] transition-colors"
      >
        <span class="material-symbols-outlined text-[14px] text-primary-container">add</span>
        <span class="font-medium">+ New Collection</span>
      </button>
      <div
        class="flex items-center gap-1.5 px-2 py-0.5 text-outline text-[10px] truncate"
        title="Vault: Finland Winter 2026"
      >
        <span class="material-symbols-outlined text-[12px] shrink-0 text-primary-container/70">nature_people</span>
        <span class="truncate">Vault / Finland Winter 2026</span>
      </div>
    </div>
  </aside>
</template>
