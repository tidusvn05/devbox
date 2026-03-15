use crate::db::Database;
use crate::db::repository::Repository;
use crate::models::*;
use uuid::Uuid;

pub struct ProjectService<'a> {
    db: &'a Database,
}

impl<'a> ProjectService<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn create_project(&self, input: CreateProject) -> Result<Project, String> {
        let repo = Repository::new(self.db);
        repo.create_project(&input).map_err(|e| e.to_string())
    }

    pub fn get_project(&self, id: Uuid) -> Result<Project, String> {
        let repo = Repository::new(self.db);
        repo.get_project(id).map_err(|e| e.to_string())
    }

    pub fn list_projects(&self) -> Result<Vec<Project>, String> {
        let repo = Repository::new(self.db);
        repo.list_projects().map_err(|e| e.to_string())
    }

    pub fn update_project(&self, id: Uuid, input: UpdateProject) -> Result<Project, String> {
        let repo = Repository::new(self.db);
        repo.update_project(id, &input).map_err(|e| e.to_string())
    }

    pub fn delete_project(&self, id: Uuid) -> Result<(), String> {
        let repo = Repository::new(self.db);
        repo.delete_project(id).map_err(|e| e.to_string())
    }

    pub fn create_environment(&self, input: CreateEnvironment) -> Result<Environment, String> {
        let repo = Repository::new(self.db);
        repo.create_environment(&input).map_err(|e| e.to_string())
    }

    pub fn list_environments(&self, project_id: Uuid) -> Result<Vec<Environment>, String> {
        let repo = Repository::new(self.db);
        repo.list_environments(project_id).map_err(|e| e.to_string())
    }

    pub fn update_environment(&self, id: Uuid, input: UpdateEnvironment) -> Result<Environment, String> {
        let repo = Repository::new(self.db);
        repo.update_environment(id, &input).map_err(|e| e.to_string())
    }

    pub fn delete_environment(&self, id: Uuid) -> Result<(), String> {
        let repo = Repository::new(self.db);
        repo.delete_environment(id).map_err(|e| e.to_string())
    }
}
