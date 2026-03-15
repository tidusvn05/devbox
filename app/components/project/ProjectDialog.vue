<script setup lang="ts">
import { ref, watch } from 'vue'
import type { Project, CreateProject } from '~/types/project'

const props = defineProps<{
  open: boolean
  project?: Project | null // if set, edit mode
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  created: [project: Project]
  updated: [project: Project]
}>()

const { createProject, updateProject } = useProject()

const isEdit = computed(() => !!props.project)

const form = ref<CreateProject>({
  name: '',
  description: '',
  color: '#6366f1',
  icon: '',
  directory: '',
  folder: '',
})

watch(() => props.project, (p) => {
  if (p) {
    form.value = {
      name: p.name,
      description: p.description ?? '',
      color: p.color,
      icon: p.icon ?? '',
      directory: p.directory ?? '',
      folder: p.folder ?? '',
    }
  } else {
    form.value = { name: '', description: '', color: '#6366f1', icon: '', directory: '', folder: '' }
  }
})

const loading = ref(false)
const error = ref<string | null>(null)

async function onSubmit() {
  if (!form.value.name.trim()) {
    error.value = 'Project name is required'
    return
  }

  loading.value = true
  error.value = null

  try {
    if (isEdit.value && props.project) {
      const updated = await updateProject(props.project.id, form.value)
      if (updated) {
        emit('updated', updated)
        emit('update:open', false)
      }
    } else {
      const created = await createProject({
        ...form.value,
        name: form.value.name.trim(),
      })
      if (created) {
        emit('created', created)
        emit('update:open', false)
      }
    }
  } finally {
    loading.value = false
  }
}

const presetColors = [
  '#6366f1', '#8b5cf6', '#ec4899', '#ef4444', '#f97316',
  '#f59e0b', '#22c55e', '#14b8a6', '#3b82f6', '#06b6d4',
]
</script>

<template>
  <UModal :open="open" @update:open="emit('update:open', $event)">
    <template #content>
      <div class="p-4">
        <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)] mb-4">
          {{ isEdit ? 'Edit Project' : 'New Project' }}
        </h2>

        <form @submit.prevent="onSubmit" class="space-y-3">
          <UFormField label="Project Name" name="name" :error="error ?? undefined">
            <UInput
              v-model="form.name"
              placeholder="My App"
              autofocus
            />
          </UFormField>

          <UFormField label="Description" name="description">
            <UTextarea
              v-model="form.description"
              placeholder="Optional description..."
              :rows="2"
            />
          </UFormField>

          <UFormField label="Directory" name="directory">
            <UInput
              v-model="form.directory"
              placeholder="/path/to/project"
              icon="i-lucide-folder"
            />
          </UFormField>

          <UFormField label="Color" name="color">
            <div class="flex items-center gap-2">
              <div class="flex gap-1.5 flex-wrap">
                <button
                  v-for="color in presetColors"
                  :key="color"
                  type="button"
                  class="size-6 rounded-full ring-offset-2 ring-offset-[var(--ui-bg)] transition-all"
                  :class="form.color === color ? 'ring-2 ring-[var(--ui-primary)]' : ''"
                  :style="{ backgroundColor: color }"
                  @click="form.color = color"
                />
              </div>
              <input
                v-model="form.color"
                type="color"
                class="size-6 rounded cursor-pointer border-0 bg-transparent"
              />
            </div>
          </UFormField>

          <div class="flex justify-end gap-2 pt-2">
            <UButton variant="ghost" color="neutral" @click="emit('update:open', false)">
              Cancel
            </UButton>
            <UButton type="submit" :loading="loading">
              {{ isEdit ? 'Save Changes' : 'Create Project' }}
            </UButton>
          </div>
        </form>
      </div>
    </template>
  </UModal>
</template>
