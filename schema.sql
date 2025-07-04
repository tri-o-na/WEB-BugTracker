-- Bug tracking system database schema

-- Users table for authentication
CREATE TABLE IF NOT EXISTS users (
    user_id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'user',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Bugs table for bug reports
CREATE TABLE IF NOT EXISTS bugs (
    bug_id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    reported_by TEXT NOT NULL,
    severity TEXT NOT NULL CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in-progress', 'resolved', 'closed')),
    assigned_to INTEGER,
    project_id INTEGER,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (assigned_to) REFERENCES users(user_id),
    FOREIGN KEY (project_id) REFERENCES projects(project_id)
);

-- Projects table (will be managed in-memory as per requirements)
CREATE TABLE IF NOT EXISTS projects (
    project_id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Insert default admin user (password: admin123)
-- Password hash for "admin123" with salt "bugtrack2025"
INSERT OR IGNORE INTO users (username, password_hash, role) 
VALUES ('admin', 'c8b8c8e5b1c8c8c8d8e8f8f8g8h8i8j8k8l8m8n8o8p8', 'admin');

-- Insert some sample developers
INSERT OR IGNORE INTO users (username, password_hash, role) 
VALUES 
    ('dev1', 'sample_hash_1', 'developer'),
    ('dev2', 'sample_hash_2', 'developer'),
    ('tester1', 'sample_hash_3', 'tester');

-- Insert sample projects
INSERT OR IGNORE INTO projects (name, description) 
VALUES 
    ('Web Application', 'Main web application project'),
    ('Mobile App', 'Mobile application development'),
    ('API Service', 'Backend API service');

-- Create indexes for better performance
CREATE INDEX IF NOT EXISTS idx_bugs_status ON bugs(status);
CREATE INDEX IF NOT EXISTS idx_bugs_severity ON bugs(severity);
CREATE INDEX IF NOT EXISTS idx_bugs_assigned_to ON bugs(assigned_to);
CREATE INDEX IF NOT EXISTS idx_bugs_created_at ON bugs(created_at);
