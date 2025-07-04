use actix_web::{web, HttpResponse, HttpRequest, Result};
use tera::Tera;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use crate::{models::*, error::*, db::Database, auth::*};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RemoveBugRequest {
    pub bug_id: String,
}

// Application state
pub struct AppState {
    pub db: Database,
    pub auth_service: AuthService,
    pub session_manager: SessionManager,
    pub projects: Arc<Mutex<Vec<Project>>>,
    pub tera: Tera,
}

impl AppState {
    pub async fn new(database_url: &str) -> Result<Self, AppError> {
        let db = Database::new(database_url).await?;
        let auth_service = AuthService::new();
        let session_manager = SessionManager::new();
        
        // Load projects from database into memory (ignore errors, use empty list as fallback)
        let projects_from_db = db.get_projects_from_db().await.unwrap_or_default();
        let projects = Arc::new(Mutex::new(projects_from_db));
        
        // Initialize Tera templates with built-in templates
        let mut tera = Tera::default();
        
        // Add built-in templates
        tera.add_raw_templates(vec![
            ("login.html", include_str!("../templates/login.html")),
            ("bug_assign.html", include_str!("../templates/bug_assign.html")),
            ("bug_assigned.html", include_str!("../templates/bug_assigned.html")),
            ("error.html", include_str!("../templates/error.html")),
            ("bugs_list.html", include_str!("../templates/bugs_list.html")),
            ("projects.html", include_str!("../templates/projects.html")),
            ("users.html", include_str!("../templates/users.html")),
            ("register.html", include_str!("../templates/register.html")),
            ("bug_new.html", include_str!("../templates/bug_new.html")),
        ]).unwrap_or_else(|e| {
            log::warn!("Failed to add templates: {}", e);
        });
        
        Ok(AppState {
            db,
            auth_service,
            session_manager,
            projects,
            tera,
        })
    }
}

// Helper function to get session from request headers or cookies
fn get_session_token(req: &HttpRequest) -> Option<String> {
    // First try Authorization header (for API calls)
    if let Some(auth_header) = req.headers().get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ") {
                return Some(token.to_string());
            }
        }
    }
    
    // Then try cookie (for browser navigation)
    if let Some(cookie_header) = req.headers().get("Cookie") {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let cookie = cookie.trim();
                if let Some(token) = cookie.strip_prefix("auth_token=") {
                    return Some(token.to_string());
                }
            }
        }
    }
    
    None
}

// Helper function to check if user is authenticated (for protected routes)
fn check_authentication(state: &web::Data<AppState>, req: &HttpRequest) -> Result<UserSession, AppError> {
    let token = get_session_token(req)
        .ok_or_else(|| AppError::Authentication("Authentication required. Please login first.".to_string()))?;
    
    let session = state.session_manager.get_session(&token)
        .ok_or_else(|| AppError::Authentication("Invalid session. Please login again.".to_string()))?;
    
    if !state.session_manager.is_valid_session(&token) {
        return Err(AppError::Authentication("Session expired. Please login again.".to_string()));
    }
    
    Ok(session)
}

// Helper function to check if user is admin
fn check_admin_role(state: &web::Data<AppState>, req: &HttpRequest) -> Result<UserSession, AppError> {
    let session = check_authentication(state, req)?;
    
    let role = Role::from(session.role.as_str());
    if !role.can_create_project() {
        return Err(AppError::Authorization("Admin access required".to_string()));
    }
    
    Ok(session)
}

// Bug endpoints

// POST /bugs/new - Create a new bug report (Protected)
pub async fn create_bug(
    state: web::Data<AppState>,
    new_bug: web::Json<NewBug>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first
    check_authentication(&state, &req)?;
    
    // Validate input
    if new_bug.title.trim().is_empty() {
        return Err(AppError::Validation("Title cannot be empty".to_string()));
    }
    if new_bug.description.trim().is_empty() {
        return Err(AppError::Validation("Description cannot be empty".to_string()));
    }
    if new_bug.reported_by.trim().is_empty() {
        return Err(AppError::Validation("Reporter name cannot be empty".to_string()));
    }
    if !["low", "medium", "high", "critical"].contains(&new_bug.severity.as_str()) {
        return Err(AppError::Validation("Invalid severity level".to_string()));
    }

    let bug = state.db.create_bug(new_bug.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(bug)))
}

// GET /bugs - List all bugs with optional filtering (Protected)
pub async fn get_bugs(
    state: web::Data<AppState>,
    query: web::Query<BugQueryParams>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first
    check_authentication(&state, &req)?;
    
    let bugs = state.db.get_bugs(query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(bugs)))
}

// GET /bugs/:id - Get a specific bug by ID (Protected)
pub async fn get_bug_by_id(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first
    check_authentication(&state, &req)?;
    
    let bug_id_str = path.into_inner();
    let bug_id = Uuid::parse_str(&bug_id_str)
        .map_err(|_| AppError::Validation("Invalid UUID format".to_string()))?;
    
    let bug = state.db.get_bug_by_id(&bug_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(bug)))
}

// PATCH /bugs/:id - Update a bug (Protected)
pub async fn update_bug(
    state: web::Data<AppState>,
    path: web::Path<String>,
    update: web::Json<UpdateBug>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let bug_id_str = path.into_inner();
    let bug_id = Uuid::parse_str(&bug_id_str)
        .map_err(|_| AppError::Validation("Invalid UUID format".to_string()))?;
    
    // Check if user has permission to update bugs
    let session = check_authentication(&state, &req)?;
    let role = Role::from(session.role.as_str());
    if !role.can_update_bug_status() {
        return Err(AppError::Authorization("Insufficient permissions to update bugs".to_string()));
    }
    
    let updated_bug = state.db.update_bug(&bug_id, update.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(updated_bug)))
}

// DELETE /bugs/:id - Delete a bug
pub async fn delete_bug(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    let bug_id_str = path.into_inner();
    let bug_id = Uuid::parse_str(&bug_id_str)
        .map_err(|_| AppError::Validation("Invalid UUID format".to_string()))?;
    
    // Check admin role
    check_admin_role(&state, &req)?;
    
    state.db.delete_bug(&bug_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Bug deleted successfully"
    })))
}

// POST /api/bugs/remove - Remove a bug by ID (admin only, JSON)
pub async fn remove_bug_api(
    state: web::Data<AppState>,
    req: HttpRequest,
    json: web::Json<RemoveBugRequest>,
) -> Result<HttpResponse, AppError> {
    // Check admin role
    check_admin_role(&state, &req)?;
    let bug_id = uuid::Uuid::parse_str(&json.bug_id)
        .map_err(|_| AppError::Validation("Invalid UUID format".to_string()))?;
    state.db.delete_bug(&bug_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Bug deleted successfully"
    })))
}

use std::collections::HashMap;

// POST /bugs/new - Handle Add Bug form submission
pub async fn add_bug_form_handler(
    state: web::Data<AppState>,
    mut payload: web::Payload,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    // Read raw form data
    use futures::StreamExt;
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let chunk = chunk.map_err(|e| AppError::Internal(format!("Failed to read request body: {}", e)))?;
        body.extend_from_slice(&chunk);
    }
    
    let body_str = String::from_utf8(body.to_vec())
        .map_err(|e| AppError::Internal(format!("Invalid UTF-8 in request body: {}", e)))?;
    
    // Parse form data manually
    let mut form_data = HashMap::new();
    for pair in body_str.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            let key = urlencoding::decode(key).unwrap_or_default();
            let value = urlencoding::decode(value).unwrap_or_default();
            form_data.insert(key.to_string(), value.to_string());
        }
    }
    
    // Extract required fields
    let title = form_data.get("title")
        .ok_or_else(|| AppError::Validation("Title is required".to_string()))?
        .clone();
    let description = form_data.get("description")
        .ok_or_else(|| AppError::Validation("Description is required".to_string()))?
        .clone();
    let reported_by = form_data.get("reported_by")
        .ok_or_else(|| AppError::Validation("Reporter is required".to_string()))?
        .clone();
    let severity = form_data.get("severity")
        .ok_or_else(|| AppError::Validation("Severity is required".to_string()))?
        .clone();
    let project_id = form_data.get("project_id").cloned().unwrap_or_default();
    
    // Create NewBug struct
    let new_bug = NewBug {
        title,
        description,
        reported_by,
        severity,
        project_id,
    };
    
    let _bug = state.db.create_bug(new_bug).await?;
    Ok(HttpResponse::Found()
        .insert_header(("Location", "/bugs"))
        .finish())
}

// Project endpoints

// GET /projects - Get all projects (Protected)
pub async fn get_projects(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first
    check_authentication(&state, &req)?;
    
    // Get projects from database (primary source of truth)
    let projects = state.db.get_projects_from_db().await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(projects)))
}

// POST /projects - Add a new project (admin only)
pub async fn create_project(
    state: web::Data<AppState>,
    new_project: web::Json<NewProject>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check admin role
    check_admin_role(&state, &req)?;
    
    // Validate input
    if new_project.name.trim().is_empty() {
        return Err(AppError::Validation("Project name cannot be empty".to_string()));
    }
    
    // Add to database
    let project = state.db.add_project_to_db(&new_project).await?;
    
    // Add to in-memory state (best effort, don't fail if mutex is poisoned)
    if let Ok(mut projects) = state.projects.lock() {
        projects.push(project.clone());
    }
    
    Ok(HttpResponse::Created().json(ApiResponse::success(project)))
}

// Authentication endpoints

// POST /login - User login
pub async fn login(
    state: web::Data<AppState>,
    login_req: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let user = state.db.get_user_by_username(&login_req.username).await?;
    
    if state.auth_service.authenticate(&login_req.username, &login_req.password, &user.password_hash) {
        let token = state.session_manager.create_session(&user);
        
        // Set secure HTTP cookie for browser navigation
        let cookie = format!(
            "auth_token={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=86400", 
            token
        );
        
        Ok(HttpResponse::Ok()
            .insert_header(("Set-Cookie", cookie))
            .json(LoginResponse {
                status: "success".to_string(),
                token: Some(token),
                message: Some("Login successful".to_string()),
            }))
    } else {
        Ok(HttpResponse::Unauthorized().json(LoginResponse {
            status: "failure".to_string(),
            token: None,
            message: Some("Invalid credentials".to_string()),
        }))
    }
}

// POST /api/register - Admin-only user registration (JSON API)
pub async fn register(
    state: web::Data<AppState>,
    register_req: web::Json<RegisterRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check admin role first - only admins can create users
    check_admin_role(&state, &req)?;
    
    // Validate input
    if register_req.username.trim().is_empty() {
        return Err(AppError::Validation("Username cannot be empty".to_string()));
    }
    if register_req.username.len() < 3 {
        return Err(AppError::Validation("Username must be at least 3 characters long".to_string()));
    }
    if register_req.password.len() < 6 {
        return Err(AppError::Validation("Password must be at least 6 characters long".to_string()));
    }
    
    // Check username format (alphanumeric + underscore/dot/dash)
    if !register_req.username.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '-') {
        return Err(AppError::Validation("Username can only contain letters, numbers, underscore, dot, or dash".to_string()));
    }
    
    // Hash the password
    let password_hash = state.auth_service.hash_new_password(&register_req.password);
    
    // Create the user
    match state.db.create_user(&register_req, &password_hash).await {
        Ok(user) => {
            Ok(HttpResponse::Created().json(RegisterResponse {
                status: "success".to_string(),
                user_id: Some(user.user_id),
                username: Some(user.username),
                message: Some("User created successfully".to_string()),
            }))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(RegisterResponse {
                status: "failure".to_string(),
                user_id: None,
                username: None,
                message: Some(e.to_string()),
            }))
        }
    }
}

// POST /register - Handle registration form submission (HTML form)
pub async fn register_form_handler(
    state: web::Data<AppState>,
    mut payload: web::Payload,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check admin role first - only admins can create users
    if let Err(_) = check_admin_role(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    // Read raw form data
    use futures::StreamExt;
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let chunk = chunk.map_err(|e| AppError::Internal(format!("Failed to read request body: {}", e)))?;
        body.extend_from_slice(&chunk);
    }
    
    let body_str = String::from_utf8(body.to_vec())
        .map_err(|e| AppError::Internal(format!("Invalid UTF-8 in request body: {}", e)))?;
    
    // Parse form data manually
    let mut form_data = HashMap::new();
    for pair in body_str.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            let key = urlencoding::decode(key).unwrap_or_default();
            let value = urlencoding::decode(value).unwrap_or_default();
            form_data.insert(key.to_string(), value.to_string());
        }
    }
    
    // Extract required fields
    let username = form_data.get("username")
        .ok_or_else(|| AppError::Validation("Username is required".to_string()))?
        .clone();
    let password = form_data.get("password")
        .ok_or_else(|| AppError::Validation("Password is required".to_string()))?
        .clone();
    let role = form_data.get("role").cloned().unwrap_or_else(|| "user".to_string());
    
    // Create RegisterRequest struct
    let register_req = RegisterRequest {
        username: username.trim().to_string(),
        password: password.trim().to_string(),
        role: Some(role.trim().to_string()),
    };
    
    // Validate input
    if register_req.username.trim().is_empty() {
        return Err(AppError::Validation("Username cannot be empty".to_string()));
    }
    if register_req.username.len() < 3 {
        return Err(AppError::Validation("Username must be at least 3 characters long".to_string()));
    }
    if register_req.password.len() < 6 {
        return Err(AppError::Validation("Password must be at least 6 characters long".to_string()));
    }
    
    // Check username format (alphanumeric + underscore/dot/dash)
    if !register_req.username.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '-') {
        return Err(AppError::Validation("Username can only contain letters, numbers, underscore, dot, or dash".to_string()));
    }
    
    // Hash the password
    let password_hash = state.auth_service.hash_new_password(&register_req.password);
    
    // Create the user
    match state.db.create_user(&register_req, &password_hash).await {
        Ok(_user) => {
            // Redirect to users page on success
            Ok(HttpResponse::Found()
                .insert_header(("Location", "/users"))
                .finish())
        }
        Err(e) => {
            // Return error response
            Err(AppError::Validation(e.to_string()))
        }
    }
}

// POST /logout - User logout
pub async fn logout(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Get the session token from the request
    let token = get_session_token(&req)
        .ok_or_else(|| AppError::Authentication("No authorization token provided".to_string()))?;
    
    // Remove the session
    let removed = state.session_manager.remove_session(&token);
    
    // Clear the cookie
    let clear_cookie = "auth_token=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0";
    
    if removed {
        Ok(HttpResponse::Ok()
            .insert_header(("Set-Cookie", clear_cookie))
            .json(LogoutResponse {
                status: "success".to_string(),
                message: "Logged out successfully".to_string(),
            }))
    } else {
        Ok(HttpResponse::Ok()
            .insert_header(("Set-Cookie", clear_cookie))
            .json(LogoutResponse {
                status: "success".to_string(),
                message: "Session already expired or invalid".to_string(),
            }))
    }
}

// GET /login - Show login page
pub async fn show_login_page(
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let html = state.tera.render("login.html", &tera::Context::new())
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// HTML endpoints for bug assignment

// GET /bugs/assign - Show bug assignment form (Protected)
pub async fn show_bug_assign_form(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    let bugs = state.db.get_bugs(BugQueryParams {
        status: Some("open".to_string()),
        severity: None,
        project_id: None,
        assigned_to: None,
    }).await?;
    
    let users = state.db.get_users().await?;
    let developers: Vec<_> = users.into_iter()
        .filter(|u| u.role == "developer" || u.role == "admin")
        .collect();
    
    let mut context = tera::Context::new();
    context.insert("bugs", &bugs);
    context.insert("developers", &developers);
    
    let html = state.tera.render("bug_assign.html", &context)
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// POST /bugs/assign - Process bug assignment (Protected)
pub async fn assign_bug(
    state: web::Data<AppState>,
    form: web::Form<BugAssignmentForm>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    let updated_bug = state.db.assign_bug(&form.bug_id, &form.developer_id).await?;
    
    let mut context = tera::Context::new();
    context.insert("bug", &updated_bug);
    context.insert("success", &true);
    context.insert("message", &"Bug assigned successfully!");
    
    let html = state.tera.render("bug_assigned.html", &context)
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// Additional utility endpoints

// GET /users - Get all users (Protected)
pub async fn get_users(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first
    check_authentication(&state, &req)?;
    
    let users = state.db.get_users().await?;
    // Don't return password hashes
    let safe_users: Vec<_> = users.into_iter().map(|u| serde_json::json!({
        "user_id": u.user_id,
        "username": u.username,
        "role": u.role,
        "created_at": u.created_at
    })).collect();
    
    Ok(HttpResponse::Ok().json(ApiResponse::success(safe_users)))
}

// HTML page handlers for beautiful UI

// GET /bugs - Show all bugs page (Protected)
pub async fn show_bugs_page(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    let bugs = state.db.get_bugs(BugQueryParams {
        status: None,
        severity: None,
        project_id: None,
        assigned_to: None,
    }).await?;
    
    // Calculate bug counts by status
    let total_bugs = bugs.len();
    let open_bugs = bugs.iter().filter(|b| b.status == "open").count();
    let in_progress_bugs = bugs.iter().filter(|b| b.status == "in-progress").count();
    let resolved_bugs = bugs.iter().filter(|b| b.status == "resolved").count();
    
    let mut context = tera::Context::new();
    context.insert("bugs", &bugs);
    context.insert("total_bugs", &total_bugs);
    context.insert("open_bugs", &open_bugs);
    context.insert("in_progress_bugs", &in_progress_bugs);
    context.insert("resolved_bugs", &resolved_bugs);
    
    let html = state.tera.render("bugs_list.html", &context)
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// GET /projects - Show all projects page (Protected)
pub async fn show_projects_page(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    let projects = state.projects.lock().unwrap().clone();
    
    let mut context = tera::Context::new();
    context.insert("projects", &projects);
    
    let html = state.tera.render("projects.html", &context)
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// GET /users - Show all users page (Protected)
pub async fn show_users_page(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    
    let users = state.db.get_users().await?;
    
    // Compute role counts and enrich user data
    let mut admin_count = 0;
    let mut developer_count = 0;
    let mut tester_count = 0;
    let mut users_for_template = Vec::new();
    for user in users {
        let user_initial = user.username.chars().next().map(|c| c.to_string()).unwrap_or("?".to_string());
        let role_title = match user.role.as_str() {
            "admin" => { admin_count += 1; "Admin" },
            "developer" => { developer_count += 1; "Developer" },
            "tester" => { tester_count += 1; "Tester" },
            _ => "User",
        };
        let mut user_map = serde_json::Map::new();
        user_map.insert("user_id".to_string(), serde_json::json!(user.user_id));
        user_map.insert("username".to_string(), serde_json::json!(user.username));
        user_map.insert("role".to_string(), serde_json::json!(user.role));
        user_map.insert("created_at".to_string(), serde_json::json!(user.created_at));
        user_map.insert("user_initial".to_string(), serde_json::json!(user_initial));
        user_map.insert("role_title".to_string(), serde_json::json!(role_title));
        users_for_template.push(serde_json::Value::Object(user_map));
    }
    let mut context = tera::Context::new();
    context.insert("users", &users_for_template);
    context.insert("admin_count", &admin_count);
    context.insert("developer_count", &developer_count);
    context.insert("tester_count", &tester_count);
    let html = state.tera.render("users.html", &context)
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// GET /register - Show registration page (admin only)
pub async fn show_register_page(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Only allow admins
    if let Err(_) = check_admin_role(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    let html = state.tera.render("register.html", &tera::Context::new())
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

// GET /bugs/new - Show the Add Bug form (protected)
pub async fn show_add_bug_page(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // Check authentication first - redirect to login if not authenticated
    if let Err(_) = check_authentication(&state, &req) {
        return Ok(HttpResponse::Found()
            .insert_header(("Location", "/login"))
            .finish());
    }
    let html = state.tera.render("bug_new.html", &tera::Context::new())
        .map_err(|e| AppError::Internal(format!("Template error: {}", e)))?;
    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}
