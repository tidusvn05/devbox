<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import type { Project } from '~/types/project'
import { CONNECTION_TYPE_INFO } from '~/types/connection'

const { projects, loaded, loadProjects, loadEnvironments, environments, deleteProject } = useProject()
const { connections } = useConnection()
const { showScanDialog } = useScanner()
const { showImportDialog } = useImportExport()
const router = useRouter()
const route = useRoute()

const showProjectDialog = ref(false)
const editProject = ref<Project | null>(null)
const showDeleteModal = ref(false)
const deleteTarget = ref<Project | null>(null)
const showQuickConnect = ref(false)

const featuredDbTypes = (['postgres', 'mysql', 'mongodb', 'redis', 'elasticsearch', 'sqlite'] as const)
  .map(t => CONNECTION_TYPE_INFO[t])

// Re-load on mount in case of refresh
onMounted(async () => {
  if (!loaded.value) await loadProjects()
  // Pre-load environments for all projects in parallel
  await Promise.all(
    projects.value
      .filter(p => !environments.value[p.id])
      .map(p => loadEnvironments(p.id)),
  )
})

// Open new project dialog if ?new=1
watch(() => route.query.new, (v) => {
  if (v === '1') showProjectDialog.value = true
})

async function openProject(project: Project) {
  await loadEnvironments(project.id)
  router.push(`/project/${project.id}`)
}

function onEdit(project: Project) {
  editProject.value = project
  showProjectDialog.value = true
}

function onDelete(project: Project) {
  deleteTarget.value = project
  showDeleteModal.value = true
}

async function onConfirmDelete() {
  if (deleteTarget.value) {
    await deleteProject(deleteTarget.value.id)
  }
  showDeleteModal.value = false
  deleteTarget.value = null
}

function onProjectCreated(project: Project) {
  router.push(`/project/${project.id}`)
}

const connectionCounts = computed(() => {
  const counts: Record<string, number> = {}
  for (const [projectId, envs] of Object.entries(environments.value)) {
    counts[projectId] = envs.reduce((sum, env) => sum + (connections.value[env.id]?.length ?? 0), 0)
  }
  return counts
})
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <!-- Empty state -->
    <div v-if="loaded && !projects.length" class="flex items-center justify-center h-full">
      <div class="max-w-md w-full px-6">
        <div class="text-center mb-8">
          <UIcon name="i-lucide-box" class="size-12 text-[var(--ui-primary)] mx-auto mb-3" />
          <h1 class="text-2xl font-bold text-[var(--ui-text-highlighted)]">Welcome to DevBox</h1>
          <p class="text-[var(--ui-text-muted)] mt-1">Database connections for PostgreSQL, MySQL, MongoDB, Redis, and 8 more.</p>
          <div class="flex items-center justify-center gap-3 mt-3 flex-wrap">
            <UTooltip v-for="db in featuredDbTypes" :key="db.type" :text="db.label">
              <UIcon :name="db.icon" class="size-5 opacity-70 hover:opacity-100 transition-opacity" :style="{ color: db.color }" />
            </UTooltip>
          </div>
        </div>

        <div class="space-y-3">
          <button
            class="w-full flex items-center gap-4 p-4 bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl hover:border-[var(--ui-border-accented)] hover:shadow-sm transition-all text-left group"
            @click="showScanDialog = true"
          >
            <div class="size-10 rounded-xl bg-blue-500/10 flex items-center justify-center shrink-0 group-hover:bg-blue-500/20 transition-colors">
              <UIcon name="i-lucide-folder-search" class="size-5 text-blue-500" />
            </div>
            <div>
              <p class="font-medium text-[var(--ui-text-highlighted)]">Open a Project Directory</p>
              <p class="text-sm text-[var(--ui-text-muted)]">Scan .env files automatically</p>
            </div>
            <UIcon name="i-lucide-chevron-right" class="size-4 text-[var(--ui-text-dimmed)] ml-auto opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>

          <button
            class="w-full flex items-center gap-4 p-4 bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl hover:border-[var(--ui-border-accented)] hover:shadow-sm transition-all text-left group"
            @click="showQuickConnect = true"
          >
            <div class="size-10 rounded-xl bg-green-500/10 flex items-center justify-center shrink-0 group-hover:bg-green-500/20 transition-colors">
              <UIcon name="i-lucide-zap" class="size-5 text-green-500" />
            </div>
            <div>
              <p class="font-medium text-[var(--ui-text-highlighted)]">Quick Connect</p>
              <p class="text-sm text-[var(--ui-text-muted)]">Paste a URI or fill in details</p>
            </div>
            <UIcon name="i-lucide-chevron-right" class="size-4 text-[var(--ui-text-dimmed)] ml-auto opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>

          <button
            class="w-full flex items-center gap-4 p-4 bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl hover:border-[var(--ui-border-accented)] hover:shadow-sm transition-all text-left group"
            @click="showProjectDialog = true"
          >
            <div class="size-10 rounded-xl bg-indigo-500/10 flex items-center justify-center shrink-0 group-hover:bg-indigo-500/20 transition-colors">
              <UIcon name="i-lucide-plus-circle" class="size-5 text-indigo-500" />
            </div>
            <div>
              <p class="font-medium text-[var(--ui-text-highlighted)]">Create Project Manually</p>
              <p class="text-sm text-[var(--ui-text-muted)]">Set up from scratch</p>
            </div>
            <UIcon name="i-lucide-chevron-right" class="size-4 text-[var(--ui-text-dimmed)] ml-auto opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>

          <button
            class="w-full flex items-center gap-4 p-4 bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl hover:border-[var(--ui-border-accented)] hover:shadow-sm transition-all text-left group"
            @click="showImportDialog = true"
          >
            <div class="size-10 rounded-xl bg-amber-500/10 flex items-center justify-center shrink-0 group-hover:bg-amber-500/20 transition-colors">
              <UIcon name="i-lucide-download" class="size-5 text-amber-500" />
            </div>
            <div>
              <p class="font-medium text-[var(--ui-text-highlighted)]">Import from File</p>
              <p class="text-sm text-[var(--ui-text-muted)]">.devbox, .json, .yaml, .env</p>
            </div>
            <UIcon name="i-lucide-chevron-right" class="size-4 text-[var(--ui-text-dimmed)] ml-auto opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>
        </div>

        <div class="text-center mt-6 space-y-1.5">
          <p class="text-xs text-[var(--ui-text-dimmed)]">Drop files anywhere to import</p>
          <p class="text-xs text-[var(--ui-text-dimmed)]">
            Tip: Press
            <kbd class="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] font-mono bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)]">⌘K</kbd>
            to search anything
          </p>
        </div>
      </div>
    </div>

    <!-- Project grid -->
    <div v-else-if="loaded" class="p-6">
      <div class="flex items-center justify-between mb-4">
        <h2 class="text-lg font-semibold text-[var(--ui-text-highlighted)]">Projects</h2>
        <UButton icon="i-lucide-plus" size="sm" @click="showProjectDialog = true">New Project</UButton>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        <ProjectProjectCard
          v-for="project in projects"
          :key="project.id"
          :project="project"
          :environments="environments[project.id]"
          :connection-count="connectionCounts[project.id]"
          @open="openProject"
          @edit="onEdit"
          @delete="onDelete"
        />
      </div>
    </div>

    <!-- Loading state -->
    <div v-else class="flex items-center justify-center h-full">
      <UIcon name="i-lucide-loader-circle" class="size-6 animate-spin text-[var(--ui-primary)]" />
    </div>

    <!-- Quick Connect -->
    <ConnectionQuickConnectDialog
      v-model:open="showQuickConnect"
      @connected="loadProjects"
    />

    <!-- Dialogs -->
    <ProjectProjectDialog
      v-model:open="showProjectDialog"
      :project="editProject"
      @created="onProjectCreated"
      @updated="() => { showProjectDialog = false; editProject = null }"
    />

    <!-- Delete confirmation modal -->
    <UModal v-model:open="showDeleteModal">
      <template #content>
        <div class="p-4 space-y-4">
          <div class="flex items-start gap-3">
            <UIcon name="i-lucide-trash-2" class="size-5 text-red-500 shrink-0 mt-0.5" />
            <div>
              <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Delete "{{ deleteTarget?.name }}"?</h3>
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
  </div>
</template>
