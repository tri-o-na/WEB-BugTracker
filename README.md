# Bug Tracker System - Group 7 Practical

## Introduction

This is a Rust-based web application for a software company's internal bug-tracking system. It leverages the **Actix Web** framework for robust web handling and **SQLite** for data persistence. The system prioritizes **security**, **scalability**, and **maintainability**, offering both **JSON APIs** for programmatic access and **server-side rendered HTML** pages for user interaction.

---

## Features Implemented

### Core Functionality (API Endpoints - JSON)

1. **Bug Report Creation** (`POST /api/bugs/new`)
   - Allows creation of new bug reports with details like `title`, `description`, `reported_by`, and `severity`.
   - Accepts JSON payload and returns the created bug record, including a unique `bug_id`.
   - Includes proper error handling for invalid input data.

2. **Bug Listing** (`GET /api/bugs`)
   - Retrieves all bug reports.
   - Supports optional query parameters: `status`, `severity`, or `project_id`.

3. **Retrieve Specific Bug** (`GET /api/bugs/{id}`)
   - Fetches a single bug report by its `bug_id`.
   - Returns `404 Not Found` if the bug does not exist.

4. **Update Bug Details** (`PATCH /api/bugs/{id}`)
   - Modifies existing bug details (`status`, `assigned_to`, `severity`, `title`, `description`, or `project_id`).
   - Returns the updated bug record.

5. **Delete Bug Report** (`DELETE /api/bugs/{id}`)
   - Removes a bug report by its `bug_id`.
   - Returns a status confirmation or `404` if not found.

6. **Project Management (API)**
   - `GET /api/projects`: List all projects.
   - `POST /api/projects`: Add a new project.

7. **User Management (API)**
   - `GET /api/users`: List users (excluding password hashes).
   - `POST /api/register`: User registration with username, password, and optional role.
   - `POST /api/login`: Authenticate and issue session token.
   - `GET /api/logout`: Invalidate the session token.

---

## Authentication & Authorization

- **Session-based authentication** with tokens issued on login.
- **Middleware** protects API and HTML routes (except login/registration).
- **Role-based authorization** (Admin, Developer, Tester, User) partially implemented.

---

## Application State Management

- Shared app state (`AppState`) includes:
  - DB connection pool
  - Auth service
  - Session manager
  - In-memory project list (`Arc<Mutex<Vec<Project>>>`)

---

## Server-Side Rendered HTML Pages

- `/login`: User authentication page.
- `/bugs/assign`: Assign open bugs to developers via dynamic dropdowns.
- Confirmation page after assigning bug.
- `/bugs`: List of all bugs with filtering (status, severity, search).
- `/projects`: View and create projects.
- `/users`: View and register users.
- `/error`: Friendly error display page.

---

## Extra Features / Improvements

- **Enhanced UI**: Modern, user-friendly styling for all pages.
- **Client-Side Filtering**: Real-time JS-based filtering on `/bugs` and `/users`.
- **Logout Functionality**: Clears session token and redirects to login.
- **User Registration via HTML**: Accessible on `/users`.
- **Dynamic Dropdowns**: Populated from API data.
- **Error Handling Pages**: Custom error display.
- **Session Management**: Local storage token, validated on each request, 24h expiry.
- **Centralized Error Handling**: `AppError` enum ensures consistent HTTP responses.
- **Improved Logging**: Tracks server events, DB ops, and more.
- **Password Hashing**: SHA256 with salt.
- **UUIDs**: Used for unique bug IDs.

---

## Project Structure

```txt
src/
├── main.rs         # Entry point: sets up server, routes, and state
├── models.rs       # Data structures for bugs, users, projects, etc.
├── db.rs           # Database interaction (CRUD) using sqlx
├── auth.rs         # Password hashing, session management, login logic
├── handler.rs      # Business logic and HTML rendering
├── error.rs        # Custom error types and HTTP responses
templates/           # Server-side HTML templates
schema.sql           # SQLite schema for DB table setup
