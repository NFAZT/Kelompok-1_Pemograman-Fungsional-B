<script setup lang="ts">
defineProps<{ title?: string }>()
</script>

<template>
  <div class="min-h-screen flex bg-gray-50 text-gray-900">
    <aside class="w-60 bg-white border-r border-gray-200 flex flex-col">
      <div class="px-6 py-4 flex items-center gap-3 border-b border-gray-200">
        <div
          class="h-9 w-9 rounded-2xl bg-indigo-600 flex items-center justify-center text-white font-semibold text-lg"
        >
          📚
        </div>
        <div>
          <p class="text-sm font-semibold">Sudut Buku</p>
          <p class="text-[11px] text-gray-400">Admin panel</p>
        </div>
      </div>

      <nav class="flex-1 px-3 py-4 space-y-1 text-sm">
        <RouterLink to="/dashboard" v-slot="{ isActive }">
          <div
            :class="[
              'flex items-center gap-2 px-3 py-2 rounded-xl cursor-pointer',
              isActive
                ? 'bg-indigo-50 text-indigo-700 font-semibold'
                : 'text-gray-600 hover:bg-gray-50 hover:text-gray-900',
            ]"
          >
            <span class="text-lg">📊</span>
            <span>Dashboard</span>
          </div>
        </RouterLink>

        <RouterLink to="/books" v-slot="{ isActive }">
          <div
            :class="[
              'flex items-center gap-2 px-3 py-2 rounded-xl cursor-pointer',
              isActive
                ? 'bg-indigo-50 text-indigo-700 font-semibold'
                : 'text-gray-600 hover:bg-gray-50 hover:text-gray-900',
            ]"
          >
            <span class="text-lg">📖</span>
            <span>Books</span>
          </div>
        </RouterLink>

        <RouterLink to="/members" v-slot="{ isActive }">
          <div
            :class="[
              'flex items-center gap-2 px-3 py-2 rounded-xl cursor-pointer',
              isActive
                ? 'bg-indigo-50 text-indigo-700 font-semibold'
                : 'text-gray-600 hover:bg-gray-50 hover:text-gray-900',
            ]"
          >
            <span class="text-lg">👥</span>
            <span>Members</span>
          </div>
        </RouterLink>

        <RouterLink to="/loans" v-slot="{ isActive }">
          <div
            :class="[
              'flex items-center gap-2 px-3 py-2 rounded-xl cursor-pointer',
              isActive
                ? 'bg-indigo-50 text-indigo-700 font-semibold'
                : 'text-gray-600 hover:bg-gray-50 hover:text-gray-900',
            ]"
          >
            <span class="text-lg">📄</span>
            <span>Loans</span>
          </div>
        </RouterLink>
      </nav>
    </aside>

    <div class="flex-1 flex flex-col">
      <header
        class="h-16 flex items-center justify-between px-8 border-b border-gray-200 bg-white"
      >
        <div class="text-sm font-medium text-gray-500">
          {{ title }}
        </div>
        <div class="flex items-center gap-4">
          <button
            class="text-gray-400 hover:text-gray-600 text-lg"
            aria-label="Notifications"
          >
            🔔
          </button>
          <div
            class="h-9 w-9 rounded-full bg-indigo-600 text-white text-sm font-semibold flex items-center justify-center"
          >
            AD
          </div>
        </div>
      </header>

      <main class="flex-1 overflow-y-auto">
        <div class="max-w-6xl mx-auto px-8 py-6">
          <slot />
        </div>
      </main>
    </div>
  </div>
</template>