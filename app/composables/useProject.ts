import { ref } from 'vue'
import type { Project, Environment, CreateProject, UpdateProject, CreateEnvironment, UpdateEnvironment } from '~/types/project'

// Module-level singletons
const projects = ref<Project[]>([])
const environments = ref<Record<string, Environment[]>>({})
const currentProject = ref<Project | null>(null)
const currentEnvironmentId = ref<string | null>(null)
const loaded = ref(false)

export function useProject() {
  const tauri = useTauri()
  const toast = useToast()

  async function loadProjects() {
    try {
      projects.value = await tauri.listProjects()
      loaded.value = true
    } catch (e) {
      toast.add({ title: 'Error loading projects', description: String(e), color: 'error' })
    }
  }

  async function loadEnvironments(projectId: string) {
    try {
      environments.value[projectId] = await tauri.listEnvironments(projectId)
    } catch (e) {
      toast.add({ title: 'Error loading environments', description: String(e), color: 'error' })
    }
  }

  async function createProject(args: CreateProject): Promise<Project | null> {
    try {
      const project = await tauri.createProject(args)
      projects.value.push(project)
      return project
    } catch (e) {
      toast.add({ title: 'Error creating project', description: String(e), color: 'error' })
      return null
    }
  }

  async function updateProject(id: string, args: UpdateProject): Promise<Project | null> {
    try {
      const updated = await tauri.updateProject(id, args)
      const idx = projects.value.findIndex(p => p.id === id)
      if (idx !== -1) projects.value[idx] = updated
      if (currentProject.value?.id === id) currentProject.value = updated
      return updated
    } catch (e) {
      toast.add({ title: 'Error updating project', description: String(e), color: 'error' })
      return null
    }
  }

  async function deleteProject(id: string): Promise<boolean> {
    try {
      await tauri.deleteProject(id)
      projects.value = projects.value.filter(p => p.id !== id)
      if (currentProject.value?.id === id) currentProject.value = null
      delete environments.value[id]
      return true
    } catch (e) {
      toast.add({ title: 'Error deleting project', description: String(e), color: 'error' })
      return false
    }
  }

  async function createEnvironment(args: CreateEnvironment): Promise<Environment | null> {
    try {
      const env = await tauri.createEnvironment(args)
      if (!environments.value[args.projectId]) environments.value[args.projectId] = []
      environments.value[args.projectId].push(env)
      return env
    } catch (e) {
      toast.add({ title: 'Error creating environment', description: String(e), color: 'error' })
      return null
    }
  }

  async function updateEnvironment(id: string, projectId: string, args: UpdateEnvironment): Promise<Environment | null> {
    try {
      const updated = await tauri.updateEnvironment(id, args)
      const envs = environments.value[projectId]
      if (envs) {
        const idx = envs.findIndex(e => e.id === id)
        if (idx !== -1) envs[idx] = updated
      }
      return updated
    } catch (e) {
      toast.add({ title: 'Error updating environment', description: String(e), color: 'error' })
      return null
    }
  }

  async function deleteEnvironment(id: string, projectId: string): Promise<boolean> {
    try {
      await tauri.deleteEnvironment(id)
      if (environments.value[projectId]) {
        environments.value[projectId] = environments.value[projectId].filter(e => e.id !== id)
      }
      if (currentEnvironmentId.value === id) {
        currentEnvironmentId.value = environments.value[projectId]?.[0]?.id ?? null
      }
      return true
    } catch (e) {
      toast.add({ title: 'Error deleting environment', description: String(e), color: 'error' })
      return false
    }
  }

  function getProject(id: string): Project | undefined {
    return projects.value.find(p => p.id === id)
  }

  function getEnvironments(projectId: string): Environment[] {
    return environments.value[projectId] ?? []
  }

  function selectProject(project: Project) {
    currentProject.value = project
    const envs = environments.value[project.id]
    if (envs?.length) {
      currentEnvironmentId.value = envs[0].id
    }
  }

  return {
    projects,
    environments,
    currentProject,
    currentEnvironmentId,
    loaded,
    loadProjects,
    loadEnvironments,
    createProject,
    updateProject,
    deleteProject,
    createEnvironment,
    updateEnvironment,
    deleteEnvironment,
    getProject,
    getEnvironments,
    selectProject,
  }
}
