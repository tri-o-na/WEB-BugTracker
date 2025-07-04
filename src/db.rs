use sqlx::{SqlitePool, Row};
use uuid::Uuid;
use crate::{models::*, error::*};

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> AppResult<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        
        // Skip automatic migrations for simplicity in this demo
        
        // Create tables if they don't exist (fallback)
        let schema = include_str!("../schema.sql");
        for statement in schema.split(';') {
            let statement = statement.trim();
            if !statement.is_empty() {
                if let Err(e) = sqlx::query(statement).execute(&pool).await {
                    log::warn!("Failed to execute schema statement: {}", e);
                }
            }
        }
        
        Ok(Database { pool })
    }

    // Bug operations
    pub async fn create_bug(&self, new_bug: NewBug) -> AppResult<Bug> {
        let bug_id = Uuid::new_v4();
        let bug_id_str = bug_id.to_string();
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        // Insert into database with string representation of UUID
        sqlx::query(
            r#"
            INSERT INTO bugs (bug_id, title, description, reported_by, severity, project_id, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#
        )
        .bind(&bug_id_str)
        .bind(&new_bug.title)
        .bind(&new_bug.description)
        .bind(&new_bug.reported_by)
        .bind(&new_bug.severity)
        .bind(new_bug.project_id)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        // Return the created bug by fetching it
        self.get_bug_by_id(&bug_id).await
    }

    pub async fn get_bugs(&self, params: BugQueryParams) -> AppResult<Vec<Bug>> {
        let mut query = "SELECT bug_id, title, description, reported_by, severity, status, assigned_to, project_id, created_at, updated_at FROM bugs WHERE 1=1".to_string();
        let mut conditions = Vec::new();

        if let Some(status) = &params.status {
            conditions.push(format!(" AND status = '{}'", status));
        }
        if let Some(severity) = &params.severity {
            conditions.push(format!(" AND severity = '{}'", severity));
        }
        if let Some(project_id) = params.project_id {
            conditions.push(format!(" AND project_id = {}", project_id));
        }
        if let Some(assigned_to) = params.assigned_to {
            conditions.push(format!(" AND assigned_to = {}", assigned_to));
        }

        for condition in conditions {
            query.push_str(&condition);
        }
        query.push_str(" ORDER BY created_at DESC");

        let rows = sqlx::query(&query)
            .fetch_all(&self.pool)
            .await?;

        let mut bugs = Vec::new();
        for row in rows {
            let bug_id_str: String = row.get("bug_id");
            let bug_id = Uuid::parse_str(&bug_id_str)
                .map_err(|e| AppError::Internal(format!("Invalid UUID: {}", e)))?;
            
            bugs.push(Bug {
                bug_id,
                title: row.get("title"),
                description: row.get("description"),
                reported_by: row.get("reported_by"),
                severity: row.get("severity"),
                status: row.get("status"),
                assigned_to: row.get("assigned_to"),
                project_id: row.get("project_id"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            });
        }

        Ok(bugs)
    }

    pub async fn get_bug_by_id(&self, bug_id: &Uuid) -> AppResult<Bug> {
        let bug_id_str = bug_id.to_string();
        
        let row = sqlx::query(
            "SELECT bug_id, title, description, reported_by, severity, status, assigned_to, project_id, created_at, updated_at FROM bugs WHERE bug_id = ?1"
        )
        .bind(&bug_id_str)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Bug with id {} not found", bug_id)))?;

        Ok(Bug {
            bug_id: *bug_id,
            title: row.get("title"),
            description: row.get("description"),
            reported_by: row.get("reported_by"),
            severity: row.get("severity"),
            status: row.get("status"),
            assigned_to: row.get("assigned_to"),
            project_id: row.get("project_id"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn update_bug(&self, bug_id: &Uuid, update: UpdateBug) -> AppResult<Bug> {
        let bug_id_str = bug_id.to_string();
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        // Update timestamp first
        sqlx::query("UPDATE bugs SET updated_at = ?1 WHERE bug_id = ?2")
            .bind(&now)
            .bind(&bug_id_str)
            .execute(&self.pool)
            .await?;

        // Update individual fields if provided
        if let Some(title) = &update.title {
            sqlx::query("UPDATE bugs SET title = ?1 WHERE bug_id = ?2")
                .bind(title)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }
        if let Some(description) = &update.description {
            sqlx::query("UPDATE bugs SET description = ?1 WHERE bug_id = ?2")
                .bind(description)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }
        if let Some(status) = &update.status {
            sqlx::query("UPDATE bugs SET status = ?1 WHERE bug_id = ?2")
                .bind(status)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }
        if let Some(severity) = &update.severity {
            sqlx::query("UPDATE bugs SET severity = ?1 WHERE bug_id = ?2")
                .bind(severity)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }
        if let Some(assigned_to) = update.assigned_to {
            sqlx::query("UPDATE bugs SET assigned_to = ?1 WHERE bug_id = ?2")
                .bind(assigned_to)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }
        if let Some(project_id) = update.project_id {
            sqlx::query("UPDATE bugs SET project_id = ?1 WHERE bug_id = ?2")
                .bind(project_id)
                .bind(&bug_id_str)
                .execute(&self.pool)
                .await?;
        }

        self.get_bug_by_id(bug_id).await
    }

    pub async fn delete_bug(&self, bug_id: &Uuid) -> AppResult<()> {
        let bug_id_str = bug_id.to_string();
        let result = sqlx::query("DELETE FROM bugs WHERE bug_id = ?1")
            .bind(&bug_id_str)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Bug with id {} not found", bug_id)));
        }

        Ok(())
    }

    pub async fn assign_bug(&self, bug_id: &Uuid, developer_id: i64) -> AppResult<Bug> {
        let bug_id_str = bug_id.to_string();
        
        // Check if developer exists
        let developer_exists = sqlx::query("SELECT user_id FROM users WHERE user_id = ?1")
            .bind(developer_id)
            .fetch_optional(&self.pool)
            .await?;

        if developer_exists.is_none() {
            return Err(AppError::NotFound(format!("Developer with id {} not found", developer_id)));
        }

        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let result = sqlx::query(
            "UPDATE bugs SET assigned_to = ?1, status = 'in-progress', updated_at = ?2 WHERE bug_id = ?3"
        )
        .bind(developer_id)
        .bind(&now)
        .bind(&bug_id_str)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Bug with id {} not found", bug_id)));
        }

        self.get_bug_by_id(bug_id).await
    }

    // User operations
    pub async fn create_user(&self, register_req: &RegisterRequest, password_hash: &str) -> AppResult<User> {
        // Check if username already exists
        let existing_user = sqlx::query("SELECT username FROM users WHERE username = ?1")
            .bind(&register_req.username)
            .fetch_optional(&self.pool)
            .await?;

        if existing_user.is_some() {
            return Err(AppError::Conflict(format!("Username '{}' already exists", register_req.username)));
        }

        // Set default role if not provided
        let role = register_req.role.as_deref().unwrap_or("user");
        
        // Validate role
        if !["admin", "developer", "tester", "user"].contains(&role) {
            return Err(AppError::Validation("Invalid role. Must be one of: admin, developer, tester, user".to_string()));
        }

        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let result = sqlx::query(
            "INSERT INTO users (username, password_hash, role, created_at) VALUES (?1, ?2, ?3, ?4) RETURNING user_id"
        )
        .bind(&register_req.username)
        .bind(password_hash)
        .bind(role)
        .bind(&now)
        .fetch_one(&self.pool)
        .await?;

        let user_id: i64 = result.get(0);
        
        // Return the created user
        self.get_user_by_id(user_id).await
    }

    pub async fn get_user_by_username(&self, username: &str) -> AppResult<User> {
        let user = sqlx::query_as::<_, User>(
            "SELECT user_id, username, password_hash, role, created_at FROM users WHERE username = ?1"
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", username)))?;

        Ok(user)
    }

    pub async fn get_user_by_id(&self, user_id: i64) -> AppResult<User> {
        let user = sqlx::query_as::<_, User>(
            "SELECT user_id, username, password_hash, role, created_at FROM users WHERE user_id = ?1"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with id {} not found", user_id)))?;

        Ok(user)
    }

    pub async fn get_users(&self) -> AppResult<Vec<User>> {
        let users = sqlx::query_as::<_, User>(
            "SELECT user_id, username, password_hash, role, created_at FROM users ORDER BY username"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(users)
    }

    // Project operations (database fallback, but primarily in-memory)
    pub async fn get_projects_from_db(&self) -> AppResult<Vec<Project>> {
        let projects = sqlx::query_as::<_, (i64, String, Option<String>)>(
            "SELECT project_id, name, description FROM projects ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|(project_id, name, description)| Project {
            project_id,
            name,
            description,
        })
        .collect();

        Ok(projects)
    }

    pub async fn add_project_to_db(&self, project: &NewProject) -> AppResult<Project> {
        let result = sqlx::query(
            "INSERT INTO projects (name, description) VALUES (?1, ?2) RETURNING project_id"
        )
        .bind(&project.name)
        .bind(&project.description)
        .fetch_one(&self.pool)
        .await?;

        let project_id: i64 = result.get(0);
        
        Ok(Project {
            project_id,
            name: project.name.clone(),
            description: project.description.clone(),
        })
    }
}
