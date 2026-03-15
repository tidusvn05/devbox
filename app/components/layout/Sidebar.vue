<script setup lang="ts">
import { ref, computed } from 'vue'

const { projects, currentProject, selectProject, loadEnvironments } = useProject()
const { showExportDialog, showImportDialog } = useImportExport()
const { showScanDialog } = useScanner()
const router = useRouter()

const collapsed = ref(false)
const searchQuery = ref('')
const showProjectDialog = ref(false)

const filteredProjects = computed(() =>
  searchQuery.value
    ? projects.value.filter(p =>
        p.name.toLowerCase().includes(searchQuery.value.toLowerCase()),
      )
    : projects.value,
)

async function onSelectProject(project: (typeof projects.value)[0]) {
  currentProject.value = project
  await loadEnvironments(project.id)
  router.push(`/project/${project.id}`)
}

const projectContextMenu = (project: (typeof projects.value)[0]) => [
  [
    {
      label: 'Scan Directory',
      icon: 'i-lucide-folder-search',
      onSelect: () => { showScanDialog.value = true },
    },
    {
      label: 'Add Environment',
      icon: 'i-lucide-plus',
      onSelect: () => router.push(`/project/${project.id}?new-env=1`),
    },
  ],
  [
    {
      label: 'Export Project',
      icon: 'i-lucide-upload',
      onSelect: () => { showExportDialog.value = true },
    },
    {
      label: 'Delete Project',
      icon: 'i-lucide-trash-2',
      color: 'error' as const,
      onSelect: () => confirmDelete(project.id),
    },
  ],
]

const { deleteProject } = useProject()
const showDeleteModal = ref(false)
const deleteTargetId = ref<string | null>(null)

function confirmDelete(id: string) {
  deleteTargetId.value = id
  showDeleteModal.value = true
}

async function onConfirmDelete() {
  if (deleteTargetId.value) {
    await deleteProject(deleteTargetId.value)
  }
  showDeleteModal.value = false
  deleteTargetId.value = null
}
</script>

<template>
  <aside
    :class="[
      'flex flex-col border-r border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] transition-all duration-200 shrink-0',
      collapsed ? 'w-14' : 'w-60',
    ]"
  >
    <!-- Header -->
    <div class="p-3 border-b border-[var(--ui-border)] flex items-center gap-2">
      <button
        class="flex items-center gap-2 flex-1 min-w-0"
        @click="router.push('/')"
      >
        <UIcon name="i-lucide-box" class="size-5 shrink-0 text-[var(--ui-primary)]" />
        <span v-if="!collapsed" class="font-bold text-sm text-[var(--ui-text-highlighted)] truncate">DevBox</span>
      </button>
      <UButton
        :icon="collapsed ? 'i-lucide-panel-left-open' : 'i-lucide-panel-left-close'"
        variant="ghost"
        color="neutral"
        size="xs"
        @click="collapsed = !collapsed"
      />
    </div>

    <!-- Search -->
    <div v-if="!collapsed" class="p-2">
      <UInput
        v-model="searchQuery"
        placeholder="Search projects..."
        icon="i-lucide-search"
        size="sm"
        variant="soft"
      />
    </div>

    <!-- Section label -->
    <div v-if="!collapsed" class="px-3 py-1">
      <span class="text-[10px] font-semibold text-[var(--ui-text-muted)] uppercase tracking-widest">Projects</span>
    </div>

    <!-- Project list -->
    <nav class="flex-1 overflow-y-auto p-1.5 space-y-0.5">
      <UDropdownMenu
        v-for="project in filteredProjects"
        :key="project.id"
        :items="projectContextMenu(project)"
        :content="{ align: 'start' }"
      >
        <template #default="{ open }">
          <button
            :class="[
              'w-full flex items-center gap-2 px-2 py-1.5 rounded-lg text-sm transition-colors group text-left',
              currentProject?.id === project.id
                ? 'bg-[var(--ui-bg-accented)] text-[var(--ui-text-highlighted)] font-medium'
                : 'text-[var(--ui-text)] hover:bg-[var(--ui-bg-accented)]',
            ]"
            @click="onSelectProject(project)"
          >
            <!-- Color dot -->
            <span
              class="size-2 rounded-full shrink-0 ring-1 ring-white/20"
              :style="{ backgroundColor: project.color }"
            />
            <span v-if="!collapsed" class="flex-1 truncate">{{ project.name }}</span>
            <UIcon
              v-if="!collapsed"
              name="i-lucide-more-horizontal"
              class="size-3.5 shrink-0 opacity-0 group-hover:opacity-100 text-[var(--ui-text-muted)]"
            />
          </button>
        </template>
      </UDropdownMenu>

      <div v-if="!filteredProjects.length && !collapsed" class="px-2 py-4 text-center">
        <p class="text-xs text-[var(--ui-text-muted)]">No projects yet</p>
      </div>
    </nav>

    <!-- Footer actions -->
    <div class="p-1.5 border-t border-[var(--ui-border)] space-y-0.5">
      <UTooltip :text="collapsed ? 'New Project' : ''" :delay="0">
        <button
          :class="[
            'w-full flex items-center gap-2 px-2 py-1.5 rounded-lg text-sm text-[var(--ui-text-dimmed)] hover:bg-[var(--ui-bg-accented)] hover:text-[var(--ui-text)] transition-colors',
          ]"
          @click="showProjectDialog = true"
        >
          <UIcon name="i-lucide-plus-circle" class="size-4 shrink-0" />
          <span v-if="!collapsed">New Project</span>
        </button>
      </UTooltip>

      <UTooltip :text="collapsed ? 'Import' : ''" :delay="0">
        <button
          class="w-full flex items-center gap-2 px-2 py-1.5 rounded-lg text-sm text-[var(--ui-text-dimmed)] hover:bg-[var(--ui-bg-accented)] hover:text-[var(--ui-text)] transition-colors"
          @click="showImportDialog = true"
        >
          <UIcon name="i-lucide-download" class="size-4 shrink-0" />
          <span v-if="!collapsed">Import</span>
        </button>
      </UTooltip>

      <UTooltip :text="collapsed ? 'Settings' : ''" :delay="0">
        <NuxtLink
          to="/settings"
          class="flex items-center gap-2 px-2 py-1.5 rounded-lg text-sm text-[var(--ui-text-dimmed)] hover:bg-[var(--ui-bg-accented)] hover:text-[var(--ui-text)] transition-colors"
          active-class="bg-[var(--ui-bg-accented)] text-[var(--ui-text-highlighted)]"
        >
          <UIcon name="i-lucide-settings" class="size-4 shrink-0" />
          <span v-if="!collapsed">Settings</span>
        </NuxtLink>
      </UTooltip>
    </div>

    <!-- Project dialog -->
    <ProjectProjectDialog v-model:open="showProjectDialog" />

    <!-- Delete confirmation modal -->
    <UModal v-model:open="showDeleteModal">
      <template #content>
        <div class="p-4 space-y-4">
          <div class="flex items-start gap-3">
            <UIcon name="i-lucide-trash-2" class="size-5 text-red-500 shrink-0 mt-0.5" />
            <div>
              <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Delete Project</h3>
              <p class="text-sm text-[var(--ui-text-muted)] mt-1">
                This will permanently delete the project and all its connections. This action cannot be undone.
              </p>
            </div>
          </div>
          <div class="flex justify-end gap-2">
            <UButton variant="ghost" color="neutral" @click="showDeleteModal = false">Cancel</UButton>
            <UButton color="error" @click="onConfirmDelete">Delete</UButton>
          </div>
        </div>
      </template>
    </UModal>
  </aside>
</template>
