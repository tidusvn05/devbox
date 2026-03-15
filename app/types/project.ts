export interface Project {
  id: string
  name: string
  description: string | null
  color: string
  icon: string | null
  directory: string | null
  sort_order: number
  folder: string | null
  created_at: string
  updated_at: string
  last_accessed_at: string | null
}

export interface Environment {
  id: string
  project_id: string
  name: string
  color: string | null
  sort_order: number
  created_at: string
  updated_at: string
}

export interface CreateProject {
  name: string
  description?: string
  color?: string
  icon?: string
  directory?: string
  folder?: string
}

export interface UpdateProject {
  name?: string
  description?: string
  color?: string
  icon?: string
  directory?: string
  sort_order?: number
  folder?: string
}

export interface CreateEnvironment {
  projectId: string
  name: string
  color?: string
}

export interface UpdateEnvironment {
  name?: string
  color?: string
  sort_order?: number
}
