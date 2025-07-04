# Bug Tracker System

This is a Rust-based web application for an internal bug-tracking system, built using the Actix Web framework and SQLite for data storage. It's designed to handle bug reports, project records, developer accounts, issue assignment, and track bug resolution progress. The system provides both JSON API endpoints and server-side rendered HTML pages, with a focus on security, scalability, and maintainability.

## Table of Contents

1.  [Features](#features)
2.  [Project Structure](#project-structure)
3.  [Setup and Running](#setup-and-running)
4.  [API Endpoints](#api-endpoints)
5.  [HTML Pages](#html-pages)
6.  [Design Choices](#design-choices)
7.  [Future Enhancements](#future-enhancements)

## 1. Features

The application currently implements the following core functionalities:

* **Bug Management:**
    * Create new bug reports.
    * List all bug reports with optional filtering by status, severity, or project.
    * Retrieve specific bug details by ID.
    * Update existing bug details (e.g., status, assigned developer, severity, description).
    * Delete bug reports.
    * Assign open bugs to available developers via a dedicated HTML form.
* **Project Management:**
    * List all projects.
    * Create new projects.
* **User Accounts & Authentication:**
    * **User Registration:** Allows new users to sign up with a username, password, and specified role.
    * **User Login:** Authenticates users and provides a session token.
    * **User Logout:** Invalidates a user's active session.
    * List all registered users (excluding sensitive information like password hashes).
    * Role-based authorization (Admin, Developer, Tester, User roles).
* **Data Persistence:** Uses SQLite database for storing bugs, projects, and user data.
* **Session Management:** Simple in-memory session management for authenticated users using Bearer tokens.
* **Error Handling:** Custom error types with appropriate HTTP status codes for API responses and user-friendly error pages for HTML views.
* **Server-Side Rendering:** HTML pages for login, bug assignment, and confirmation pages.

## 2. Project Structure

* `src/main.rs`: Application entry point, sets up Actix Web server, state, and routes.
* `src/models.rs`: Defines data structures (structs) for bugs, projects, users, and API requests/responses, using `serde` for serialization/deserialization and `sqlx`'s `FromRow`.
* `src/db.rs`: Handles all database interactions using `sqlx` (SQLite). Contains methods for CRUD operations on bugs, users, and projects.
* `src/handler.rs`: Contains the Actix Web handler functions for all API and HTML endpoints, processing requests and building responses. Includes authentication and authorization logic.
* `src/auth.rs`: Manages authentication logic, including password hashing, session token generation, session management (`SessionManager`), and role definitions.
* `src/error.rs`: Custom error handling for the application (`AppError`), mapping internal errors to appropriate HTTP responses.
* `templates/`: Directory containing Tera template files for server-side rendered HTML pages.
    * `login.html`: User login page.
    * `bug_assign.html`: Page for assigning bugs to developers.
    * `bug_assigned.html`: Confirmation page after a bug is assigned.
    * `error.html`: Generic error display page.
* `schema.sql`: Contains SQL statements for creating the necessary database tables (bugs, users, projects).

## 3. Setup and Running

### Prerequisites

* Rust and Cargo (Rust's package manager). You can install them via [rustup](https://rustup.rs/).
* A SQLite compatible database driver (handled by `sqlx`).

### Environment Variables

The application can be configured using environment variables:

* `DATABASE_URL`: The URL for the SQLite database. Defaults to `sqlite:bugs.db`.
    * Example: `export DATABASE_URL="sqlite:./data/my_bugs.db"`
* `BIND_ADDRESS`: The address and port the server will listen on. Defaults to `127.0.0.1:8080`.
    * Example: `export BIND_ADDRESS="0.0.0.0:8000"`

### Running the Application

1.  **Clone the repository:**
    ```bash
    git clone <repository-url>
    cd <repository-name>
    ```
2.  **Build and run:**
    ```bash
    cargo run
    ```
    The server will start, typically at `http://127.0.0.1:8080`.

**Initial Admin User:**
Upon first run (or if the database is reset), an admin user with the following credentials is created:
* **Username:** `admin`
* **Password:** `admin123`
    *The hashed password will be logged to the console on startup for verification.*

## 4. API Endpoints

All API endpoints are prefixed with `/api`. Data is typically sent and received as JSON. Authentication is required for most endpoints, using a Bearer token in the `Authorization` header.

* **Authentication & User Management**
    * `POST /api/login`
        * **Request:** `{"username": "...", "password": "..."}`
        * **Response:** `{"status": "success", "token": "...", "message": "..."}`
    * `POST /api/register`
        * **Request:** `{"username": "...", "password": "...", "role": "User"}` (role can be "Admin", "Developer", "Tester", "User")
        * **Response:** `{"success": true, "message": "...", "user_id": ...}`
    * `GET /api/logout`
        * **Requires:** `Authorization: Bearer <token>` header.
        * **Response:** `{"status": "success", "message": "..."}`
    * `GET /api/users`
        * **Requires:** `Authorization: Bearer <token>` header.
        * **Response:** `[{"user_id": ..., "username": "...", "role": "...", "created_at": "..."}]` (no password hashes)

* **Bug Reports**
    * `POST /api/bugs/new`
        * **Request:** `{"title": "...", "description": "...", "reported_by": "...", "severity": "Medium", "project_id": null}`
        * **Response:** `Bug` object (JSON)
    * `GET /api/bugs`
        * **Optional Query Params:** `status=Open`, `severity=High`, `project_id=1`
        * **Response:** `[Bug, ...]` (JSON array)
    * `GET /api/bugs/{id}`
        * **Response:** `Bug` object (JSON) or `404 Not Found`
    * `PATCH /api/bugs/{id}`
        * **Request:** `{"status": "Closed", "assigned_to": 123}` (partial update)
        * **Response:** `Bug` object (JSON)
    * `DELETE /api/bugs/{id}`
        * **Response:** `200 OK` or `404 Not Found`

* **Projects**
    * `GET /api/projects`
        * **Response:** `[Project, ...]` (JSON array)
    * `POST /api/projects`
        * **Request:** `{"name": "...", "description": "..."}`
        * **Response:** `Project` object (JSON)

## 5. HTML Pages

* `GET /` : Redirects to `/login`.
* `GET /login`: Displays the login page.
* `GET /bugs/assign`: Displays a form to assign open bugs to developers.
* `POST /bugs/assign`: Processes the bug assignment form submission.

## 6. Design Choices

* **Framework:** Actix Web for its performance and robustness in Rust.
* **Database:** SQLite for simplicity and ease of setup in a demo/practical context.
* **Data Models:** Clear separation of data structures for database interaction, API requests, and API responses.
* **Authentication:** Token-based authentication using UUIDs as session tokens for simplicity. Sessions are stored in memory and expire after 24 hours.
* **Error Handling:** Centralized custom error enum (`AppError`) to provide consistent error responses across the application.
* **Templating:** Tera for server-side HTML rendering, providing dynamic content for user interfaces.
* **Concurrency:** Utilizes `Arc<Mutex>` for shared mutable state (`SessionManager`, `projects`) across Actix Web worker threads.

## 7. Future Enhancements

The following features would add significant value to the application:

* **Bug Comments and Activity Log:** Implement the ability to add comments to bugs and log all changes made to a bug, creating a comprehensive audit trail.
* **File Attachments:** Allow users to upload attachments (e.g., screenshots, logs) to bug reports.
* **User Management Panel (Admin-specific):** Develop a dedicated UI for administrators to manage user accounts (view, edit roles, reset passwords, deactivate).
* **Advanced Bug Filtering, Sorting, and Search:** Enhance the `/api/bugs` endpoint with more powerful query capabilities, including full-text search and complex multi-criteria filtering.
* **Notifications:** Implement email or in-app notifications for significant events (e.g., bug assignment, status changes, new comments).
* **Robust Session Management:** Integrate with a persistent session store (e.g., Redis) instead of in-memory for production readiness and clustered deployments.
* **Pagination:** Implement pagination for listing large sets of data (bugs, users, projects) to improve performance and user experience.
* **Frontend Framework:** Integrate a modern JavaScript frontend framework (React, Vue, Angular) to build a more interactive and dynamic single-page application, using the Rust backend purely as an API.