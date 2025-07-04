# Bug Tracker System - Group 7 Practical

A modern web-based bug tracking system built with Rust, Actix-Web, and SQLite. This application provides both RESTful APIs and server-side rendered HTML pages for comprehensive bug management.

## Table of Contents

- [Features](#features)
- [Technology Stack](#technology-stack)
- [Project Structure](#project-structure)
- [Quick Start](#quick-start)
- [API Documentation](#api-documentation)
- [Web Interface](#web-interface)
- [Authentication & Authorization](#authentication--authorization)
- [Database Schema](#database-schema)
- [Configuration](#configuration)
- [Development](#development)
- [Troubleshooting](#troubleshooting)

## Features

### Core Functionality
- **Bug Management**: Create, read, update, and delete bug reports
- **Project Management**: Organize bugs by projects
- **User Management**: Role-based user system with authentication
- **Bug Assignment**: Assign bugs to developers and track progress
- **Filtering & Search**: Filter bugs by status, severity, project, and assignee
- **Status Tracking**: Track bug lifecycle from open to closed

### Security Features
- Session-based authentication with secure tokens
- Role-based access control (Admin, Developer, Tester, User)
- Password hashing with SHA256 and salt
- Protected routes with middleware authentication
- Session expiration (24 hours)

### User Interface
- Modern, responsive web interface
- Real-time client-side filtering
- Dynamic form dropdowns
- Mobile-friendly design
- Error handling pages

## Technology Stack

- **Backend**: Rust with Actix-Web framework
- **Database**: SQLite with SQLx ORM
- **Authentication**: Session-based with secure tokens
- **Templates**: Tera templating engine
- **Frontend**: HTML5, CSS3, JavaScript
- **UUID**: Version 4 for unique identifiers
- **Logging**: env_logger for application logging

## Project Structure

```
g7_practical/
├── src/
│   ├── main.rs         # Application entry point and routing
│   ├── handler.rs      # Request handlers and business logic
│   ├── db.rs          # Database operations and queries
│   ├── models.rs      # Data structures and API models
│   ├── auth.rs        # Authentication and session management
│   └── error.rs       # Error handling and custom error types
├── templates/         # HTML templates for web interface
│   ├── login.html     # Login page
│   ├── bugs_list.html # Bug listing page
│   ├── bug_new.html   # New bug creation form
│   ├── bug_assign.html # Bug assignment form
│   ├── projects.html  # Project management page
│   ├── users.html     # User management page
│   └── error.html     # Error display page
├── migrations/        # Database migration files
├── schema.sql         # Database schema and initial data
├── Cargo.toml        # Rust dependencies
└── README.md         # This documentation
```

## Quick Start

### Prerequisites
- Rust (1.70 or later)
- SQLite3

### Installation

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd g7_practical
   ```

2. **Install dependencies**
   ```bash
   cargo build
   ```

3. **Initialize the database**
   ```bash
   sqlite3 bugs.db < schema.sql
   ```

4. **Start the server**
   ```bash
   cargo run
   ```

5. **Access the application**
   - Web Interface: http://localhost:8080
   - API Base URL: http://localhost:8080/api

### Default Credentials
- **Username**: `admin`
- **Password**: `admin123`
- **Role**: Administrator

## API Documentation

### Authentication Endpoints

#### Login
```http
POST /api/login
Content-Type: application/json

{
  "username": "admin",
  "password": "admin123"
}
```

#### Register User
```http
POST /api/register
Content-Type: application/json

{
  "username": "newuser",
  "password": "password123",
  "role": "developer"  // Optional: admin, developer, tester, user
}
```

#### Logout
```http
GET /api/logout
```

### Bug Management Endpoints

#### Create Bug
```http
POST /api/bugs
Content-Type: application/json

{
  "title": "Login button not working",
  "description": "The login button doesn't respond when clicked",
  "reported_by": "user123",
  "severity": "high",
  "project_id": "550e8400-e29b-41d4-a716-446655440001"
}
```

#### Get All Bugs
```http
GET /api/bugs
# Optional query parameters:
# ?status=open&severity=high&project_id=<uuid>&assigned_to=<uuid>
```

#### Get Bug by ID
```http
GET /api/bugs/{bug_id}
```

#### Update Bug
```http
PATCH /api/bugs/{bug_id}
Content-Type: application/json

{
  "status": "in-progress",
  "assigned_to": "3fc68b6f-25af-4c1f-b660-b37d44e78fe4",
  "severity": "medium"
}
```

#### Delete Bug
```http
DELETE /api/bugs/{bug_id}
```

### Project Management Endpoints

#### Get All Projects
```http
GET /api/projects
```

#### Create Project
```http
POST /api/projects
Content-Type: application/json

{
  "name": "Mobile App Redesign",
  "description": "Complete redesign of the mobile application"
}
```

### User Management Endpoints

#### Get All Users
```http
GET /api/users
```

## Web Interface

### Pages Available

1. **Login Page** (`/login`)
   - User authentication
   - Session management

2. **Bug List** (`/bugs`)
   - View all bugs with filtering
   - Real-time search functionality
   - Status and severity filtering

3. **New Bug** (`/bugs/new`)
   - Create new bug reports
   - Project selection
   - Severity assignment

4. **Bug Assignment** (`/bugs/assign`)
   - Assign bugs to developers
   - Dynamic user selection

5. **Projects** (`/projects`)
   - View and create projects
   - Project management interface

6. **Users** (`/users`)
   - View all users
   - User registration (admin only)

## Authentication & Authorization

### Roles and Permissions

| Role | Create Bugs | Assign Bugs | Update Status | Create Projects | Register Users |
|------|-------------|-------------|---------------|-----------------|----------------|
| Admin | ✅ | ✅ | ✅ | ✅ | ✅ |
| Developer | ✅ | ✅ | ✅ | ❌ | ❌ |
| Tester | ✅ | ✅ | ✅ | ❌ | ❌ |
| User | ✅ | ❌ | ❌ | ❌ | ❌ |

### Session Management
- Sessions expire after 24 hours
- Tokens are automatically validated on protected routes
- Logout clears session tokens

## Database Schema

### Tables

#### Users
```sql
CREATE TABLE users (
    user_id TEXT PRIMARY KEY,      -- UUID v4
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,   -- SHA256 with salt
    role TEXT NOT NULL,           -- admin, developer, tester, user
    created_at TEXT NOT NULL
);
```

#### Bugs
```sql
CREATE TABLE bugs (
    bug_id TEXT PRIMARY KEY,      -- UUID v4
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    reported_by TEXT NOT NULL,
    severity TEXT NOT NULL,       -- low, medium, high, critical
    status TEXT NOT NULL,         -- open, in-progress, resolved, closed
    assigned_to TEXT,             -- UUID reference to users
    project_id TEXT,              -- UUID reference to projects
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
```

#### Projects
```sql
CREATE TABLE projects (
    project_id TEXT PRIMARY KEY,  -- UUID v4
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT
);
```

## Configuration

### Environment Variables

- `DATABASE_URL`: SQLite database path (default: `sqlite:bugs.db`)
- `BIND_ADDRESS`: Server bind address (default: `127.0.0.1:8080`)
- `RUST_LOG`: Logging level (default: `info`)

### Example Configuration

```bash
export DATABASE_URL="sqlite:./custom_bugs.db"
export BIND_ADDRESS="0.0.0.0:3000"
export RUST_LOG="debug"
cargo run
```

## Development

### Adding New Features

1. **Models**: Define data structures in `src/models.rs`
2. **Database**: Add queries in `src/db.rs`
3. **Handlers**: Implement business logic in `src/handler.rs`
4. **Routes**: Add routes in `src/main.rs`
5. **Templates**: Create HTML templates in `templates/`

### Testing

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Build for production
cargo build --release
```

### Database Migrations

To add new database changes:

1. Create migration file in `migrations/`
2. Update `schema.sql`
3. Test with fresh database

## Troubleshooting

### Common Issues

#### Database Lock Error
```bash
# Solution: Ensure no other processes are using the database
lsof bugs.db
# Kill any processes using the database
```

#### Permission Denied
```bash
# Solution: Check file permissions
chmod 644 bugs.db
chmod 755 .
```

#### Port Already in Use
```bash
# Solution: Change the bind address
export BIND_ADDRESS="127.0.0.1:8081"
cargo run
```

#### Session Issues
- Clear browser cookies and localStorage
- Restart the server to clear in-memory sessions

### Logging

Enable detailed logging:
```bash
RUST_LOG=debug cargo run
```

Log files are written to `server.log` for debugging purposes.

### API Testing

Use curl for API testing:

```bash
# Login and get session token
curl -X POST http://localhost:8080/api/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin123"}' \
  -c cookies.txt

# Use session for authenticated requests
curl -X GET http://localhost:8080/api/bugs \
  -b cookies.txt
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

This project is developed for educational purposes as part of Group 7's practical assignment.

---

For additional support or questions, please refer to the source code comments or contact the development team.
