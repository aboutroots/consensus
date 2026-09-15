<script setup lang="ts">
import AppSidebar from "@/components/AppSidebar.vue";
import AppTopbar from "@/components/AppTopbar.vue";
import BottomStatusBar from "@/components/BottomStatusBar.vue";
</script>

<template>
  <AppTopbar />
  <AppSidebar />
  <div class="pl-72">
    <main class="w-full pt-9 min-h-screen bg-main">
      <router-view />
    </main>
  </div>
  <BottomStatusBar />
</template>
