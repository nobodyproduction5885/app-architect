// Project Management Module
// Handles project lifecycle, tasks, and organization

use crate::core::{AppError, Result};
use crate::drafting::Drawing2D;
use crate::estimation::CostEstimate;
use crate::modeling::Model3D;
use crate::sustainability::SustainabilityMetrics;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Project status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectStatus {
    Planning,
    Design,
    Review,
    Approved,
    InProgress,
    OnHold,
    Completed,
    Cancelled,
}

/// Project priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Architecture project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub client: String,
    pub location: String,
    pub status: ProjectStatus,
    pub priority: ProjectPriority,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub due_date: Option<DateTime<Utc>>,
    pub drawings_2d: Vec<Drawing2D>,
    pub models_3d: Vec<Model3D>,
    pub cost_estimates: Vec<CostEstimate>,
    pub sustainability: Option<SustainabilityMetrics>,
    pub tasks: Vec<Task>,
    pub documents: Vec<Document>,
    pub team_members: Vec<TeamMember>,
    pub plugin_reports: Vec<PluginRunRecord>,
}

impl Project {
    pub fn new(name: impl Into<String>, client: impl Into<String>) -> Self {
        let now = Utc::now();
        let project_id = Uuid::new_v4();

        Self {
            id: project_id,
            name: name.into(),
            description: String::new(),
            client: client.into(),
            location: String::new(),
            status: ProjectStatus::Planning,
            priority: ProjectPriority::Medium,
            created_at: now,
            updated_at: now,
            due_date: None,
            drawings_2d: Vec::new(),
            models_3d: Vec::new(),
            cost_estimates: Vec::new(),
            sustainability: Some(SustainabilityMetrics::new(project_id)),
            tasks: Vec::new(),
            documents: Vec::new(),
            team_members: Vec::new(),
            plugin_reports: Vec::new(),
        }
    }

    pub fn add_drawing(&mut self, drawing: Drawing2D) {
        self.drawings_2d.push(drawing);
        self.updated_at = Utc::now();
    }

    pub fn add_model(&mut self, model: Model3D) {
        self.models_3d.push(model);
        self.updated_at = Utc::now();
    }

    pub fn add_cost_estimate(&mut self, estimate: CostEstimate) {
        self.cost_estimates.push(estimate);
        self.updated_at = Utc::now();
    }

    pub fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
        self.updated_at = Utc::now();
    }

    pub fn add_team_member(&mut self, member: TeamMember) {
        self.team_members.push(member);
        self.updated_at = Utc::now();
    }

    pub fn record_plugin_report(&mut self, report: PluginRunRecord) {
        self.plugin_reports.push(report);
        self.updated_at = Utc::now();
    }

    pub fn update_status(&mut self, status: ProjectStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    pub fn get_progress(&self) -> f64 {
        if self.tasks.is_empty() {
            return 0.0;
        }

        let completed = self
            .tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Completed))
            .count();

        (completed as f64 / self.tasks.len() as f64) * 100.0
    }

    pub fn get_total_cost(&self) -> f64 {
        self.cost_estimates.iter().map(|e| e.total()).sum()
    }
}

/// Task in a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: ProjectPriority,
    pub assigned_to: Option<Uuid>,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub dependencies: Vec<Uuid>,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            description: String::new(),
            status: TaskStatus::NotStarted,
            priority: ProjectPriority::Medium,
            assigned_to: None,
            due_date: None,
            created_at: Utc::now(),
            completed_at: None,
            dependencies: Vec::new(),
        }
    }

    pub fn complete(&mut self) {
        self.status = TaskStatus::Completed;
        self.completed_at = Some(Utc::now());
    }
}

/// Task status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    NotStarted,
    InProgress,
    Blocked,
    Review,
    Completed,
}

/// Project document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub name: String,
    pub file_type: String,
    pub file_path: String,
    pub category: DocumentCategory,
    pub uploaded_at: DateTime<Utc>,
    pub uploaded_by: Uuid,
}

/// Snapshot of plugin automation output stored with the project record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginRunRecord {
    pub plugin_name: String,
    pub summary: String,
    pub recommended_actions: Vec<String>,
    pub generated_at: DateTime<Utc>,
    pub recorded_at: DateTime<Utc>,
}

impl PluginRunRecord {
    pub fn new(
        plugin_name: impl Into<String>,
        summary: impl Into<String>,
        actions: Vec<String>,
        generated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            plugin_name: plugin_name.into(),
            summary: summary.into(),
            recommended_actions: actions,
            generated_at,
            recorded_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum DocumentCategory {
    Plan,
    Specification,
    Contract,
    Permit,
    Photo,
    Report,
    Other,
}

/// Team member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: Uuid,
    pub name: String,
    pub role: String,
    pub email: String,
    pub phone: Option<String>,
}

/// Project manager
pub struct ProjectManager {
    pub projects: Vec<Project>,
}

impl ProjectManager {
    pub fn new() -> Self {
        Self {
            projects: Vec::new(),
        }
    }

    pub fn create_project(
        &mut self,
        name: impl Into<String>,
        client: impl Into<String>,
    ) -> Project {
        let project = Project::new(name, client);
        self.projects.push(project.clone());
        project
    }

    pub fn get_project(&self, id: Uuid) -> Result<&Project> {
        self.projects
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Project with id {} not found", id)))
    }

    pub fn get_project_mut(&mut self, id: Uuid) -> Result<&mut Project> {
        self.projects
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Project with id {} not found", id)))
    }

    pub fn list_projects(&self, status: Option<ProjectStatus>) -> Vec<&Project> {
        if let Some(status) = status {
            self.projects
                .iter()
                .filter(|p| p.status == status)
                .collect()
        } else {
            self.projects.iter().collect()
        }
    }

    pub fn delete_project(&mut self, id: Uuid) -> Result<()> {
        let index = self
            .projects
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Project with id {} not found", id)))?;

        self.projects.remove(index);
        Ok(())
    }
}

impl Default for ProjectManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_creation() {
        let project = Project::new("Test Project", "Test Client");
        assert_eq!(project.name, "Test Project");
        assert_eq!(project.client, "Test Client");
        assert_eq!(project.status, ProjectStatus::Planning);
    }

    #[test]
    fn test_project_progress() {
        let mut project = Project::new("Test", "Client");

        let mut task1 = Task::new("Task 1");
        task1.complete();
        project.add_task(task1);

        project.add_task(Task::new("Task 2"));

        assert_eq!(project.get_progress(), 50.0);
    }

    #[test]
    fn test_task_creation() {
        let mut task = Task::new("Test Task");
        assert_eq!(task.status, TaskStatus::NotStarted);

        task.complete();
        assert_eq!(task.status, TaskStatus::Completed);
        assert!(task.completed_at.is_some());
    }

    #[test]
    fn test_project_manager() {
        let mut manager = ProjectManager::new();
        let project = manager.create_project("Test", "Client");

        assert_eq!(manager.projects.len(), 1);
        assert!(manager.get_project(project.id).is_ok());
    }

    #[test]
    fn test_list_projects_by_status() {
        let mut manager = ProjectManager::new();
        let p1 = manager.create_project("P1", "C1");
        if let Ok(project) = manager.get_project_mut(p1.id) {
            project.status = ProjectStatus::InProgress;
        }

        let active = manager.list_projects(Some(ProjectStatus::InProgress));
        let all = manager.list_projects(None);

        assert!(!all.is_empty());
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].status, ProjectStatus::InProgress);
    }
}
