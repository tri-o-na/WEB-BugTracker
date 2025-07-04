mod models;
mod error;
mod db;
mod auth;
mod handler;

use actix_web::{web, App, HttpServer, middleware::Logger};
use std::env;
use log::info;

use crate::handler::*;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    env_logger::init();
    
    // Load environment variables
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:bugs.db".to_string());
    let bind_address = env::var("BIND_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_string());

    info!("Starting Bug Tracker Server");
    info!("Database URL: {}", database_url);
    info!("Bind Address: {}", bind_address);

    // Initialize application state
    let app_state = AppState::new(&database_url).await
        .expect("Failed to initialize application state");

    // Update admin password hash in database
    let admin_hash = auth::create_admin_password_hash();
    info!("Admin password hash: {}", admin_hash);

    info!("Server starting at http://{}", bind_address);

    // Create shared state
    let shared_state = web::Data::new(app_state);

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(shared_state.clone())
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    // Bug endpoints
                    .route("/bugs", web::post().to(create_bug))
                    .route("/bugs/remove", web::post().to(remove_bug_api))
                    .route("/bugs", web::get().to(get_bugs))
                    .route("/bugs/{id}", web::get().to(get_bug_by_id))
                    .route("/bugs/{id}", web::patch().to(update_bug))
                    .route("/bugs/{id}", web::delete().to(delete_bug))
                    
                    // Project endpoints
                    .route("/projects", web::get().to(get_projects))
                    .route("/projects", web::post().to(create_project))
                    
                    // Authentication endpoints
                    .route("/login", web::post().to(login))
                    .route("/logout", web::get().to(logout))
                    .route("/register", web::post().to(register))
                    
                    // Utility endpoints
                    .route("/users", web::get().to(get_users))
            )
            .service(
                web::scope("")
                    // HTML endpoints (all protected except login)
                    .route("/login", web::get().to(show_login_page))
                    .route("/bugs/assign", web::get().to(show_bug_assign_form))
                    .route("/bugs/assign", web::post().to(assign_bug))
                    .route("/bugs", web::get().to(show_bugs_page))
                    .route("/projects", web::get().to(show_projects_page))
                    .route("/users", web::get().to(show_users_page))
                    .route("/register", web::get().to(show_register_page))
                    .route("/register", web::post().to(register_form_handler))
                    .route("/bug/new", web::get().to(show_add_bug_page))
                    .route("/bugs/new", web::get().to(show_add_bug_page))
                    .route("/bugs/new", web::post().to(add_bug_form_handler))
                    // Root redirect - always go to login
                    .route("/", web::get().to(|| async {
                        actix_web::HttpResponse::Found()
                            .insert_header(("Location", "/login"))
                            .finish()
                    }))
            )
    })
    .bind(&bind_address)?
    .run()
    .await
}
