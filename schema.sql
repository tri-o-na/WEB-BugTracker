-- Bug tracking system database schema

-- Users table for authentication
CREATE TABLE IF NOT EXISTS users (
    user_id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- Bugs table for bug reports
CREATE TABLE IF NOT EXISTS bugs (
    bug_id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    reported_by TEXT NOT NULL,
    severity TEXT NOT NULL CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in-progress', 'resolved', 'closed')),
    assigned_to TEXT,
    project_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (assigned_to) REFERENCES users(user_id),
    FOREIGN KEY (project_id) REFERENCES projects(project_id)
);

-- Projects table (will be managed in-memory as per requirements)
CREATE TABLE IF NOT EXISTS projects (
    project_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT
);

-- Insert default admin user (password: admin123)
-- Password hash for "admin123" with salt "bugtrack2025"  
INSERT OR IGNORE INTO users (user_id, username, password_hash, role, created_at) 
VALUES ('15c0e63a-ab9a-452c-92de-0987258f34ff', 'admin', 'fc6e4582a0162f9642bf852d3fa902014c8fe15e6fde8cd3377561ce513603ae', 'admin', '2025-07-04 15:00:00');

-- Insert some sample developers
INSERT OR IGNORE INTO users (user_id, username, password_hash, role, created_at) 
VALUES 
    ('3fc68b6f-25af-4c1f-b660-b37d44e78fe4', 'dev1', 'sample_hash_1', 'developer', '2025-07-04 15:00:00'),
    ('4fc68b6f-25af-4c1f-b660-b37d44e78fe5', 'dev2', 'sample_hash_2', 'developer', '2025-07-04 15:00:00'),
    ('5fc68b6f-25af-4c1f-b660-b37d44e78fe6', 'tester1', 'sample_hash_3', 'tester', '2025-07-04 15:00:00');

-- Insert sample projects with proper UUIDs
INSERT OR IGNORE INTO projects (project_id, name, description, created_at) 
VALUES 
    ('550e8400-e29b-41d4-a716-446655440001', 'Web Application', 'Main web application project', '2025-07-04 15:00:00'),
    ('550e8400-e29b-41d4-a716-446655440002', 'Mobile App', 'Mobile application development', '2025-07-04 15:00:00'),
    ('550e8400-e29b-41d4-a716-446655440003', 'API Service', 'Backend API service', '2025-07-04 15:00:00');

-- Create indexes for better performance
CREATE INDEX IF NOT EXISTS idx_bugs_status ON bugs(status);
CREATE INDEX IF NOT EXISTS idx_bugs_severity ON bugs(severity);
CREATE INDEX IF NOT EXISTS idx_bugs_assigned_to ON bugs(assigned_to);
CREATE INDEX IF NOT EXISTS idx_bugs_created_at ON bugs(created_at);
