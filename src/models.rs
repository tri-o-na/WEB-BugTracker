use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Serialize, FromRow, Clone)]
pub struct Bug {
    pub bug_id: Uuid,
    pub title: String,
    pub description: String,
    pub reported_by: String,
    pub severity: String,
    pub status: String,
    pub assigned_to: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct NewBug {
    pub title: String,
    pub description: String,
    pub reported_by: String,
    pub severity: String,
    #[serde(default)]
    pub project_id: String,
}



#[derive(Deserialize)]
pub struct UpdateBug {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub assigned_to: Option<Uuid>,
    pub project_id: Option<Uuid>,
}

#[derive(Serialize, Clone)]
pub struct Project {
    pub project_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct NewProject {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Serialize, FromRow)]
pub struct User {
    pub user_id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub role: Option<String>, // Optional, defaults to "user"
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub status: String,
    pub token: Option<String>,
    pub message: Option<String>,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub status: String,
    pub user_id: Option<Uuid>,
    pub username: Option<String>,
    pub message: Option<String>,
}

#[derive(Serialize)]
pub struct LogoutResponse {
    pub status: String,
    pub message: String,
}

#[derive(Deserialize)]
pub struct BugAssignmentForm {
    pub bug_id: Uuid,
    pub developer_id: Uuid,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

#[derive(Deserialize)]
pub struct BugQueryParams {
    pub status: Option<String>,
    pub severity: Option<String>,
    pub project_id: Option<Uuid>,
    pub assigned_to: Option<Uuid>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }
}