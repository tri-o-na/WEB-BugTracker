use sha2::{Digest, Sha256};
use hex;
use crate::models::*;

const SALT: &str = "bugtrack2025";

pub fn hash_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{}{}", SALT, password));
    hex::encode(hasher.finalize())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let computed_hash = hash_password(password);
    computed_hash == hash
}

pub fn generate_session_token() -> String {
    // Simple session token generation using UUID
    uuid::Uuid::new_v4().to_string()
}

pub fn create_admin_password_hash() -> String {
    hash_password("admin123")
}

pub struct AuthService;

impl AuthService {
    pub fn new() -> Self {
        Self
    }

    pub fn authenticate(&self, _username: &str, password: &str, stored_hash: &str) -> bool {
        verify_password(password, stored_hash)
    }

    pub fn hash_new_password(&self, password: &str) -> String {
        hash_password(password)
    }
}

// Simple role-based authorization
#[derive(Debug, PartialEq)]
pub enum Role {
    Admin,
    Developer,
    Tester,
    User,
}

impl From<&str> for Role {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "admin" => Role::Admin,
            "developer" => Role::Developer,
            "tester" => Role::Tester,
            _ => Role::User,
        }
    }
}

impl Role {
    pub fn can_create_project(&self) -> bool {
        matches!(self, Role::Admin)
    }

    pub fn can_update_bug_status(&self) -> bool {
        matches!(self, Role::Admin | Role::Developer | Role::Tester)
    }
}

// Simple session management (in production, use proper session store)
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<Mutex<HashMap<String, UserSession>>>,
}

#[derive(Clone)]
pub struct UserSession {
    pub role: String,
    pub created_at: std::time::SystemTime,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create_session(&self, user: &User) -> String {
        let token = generate_session_token();
        let session = UserSession {
            role: user.role.clone(),
            created_at: std::time::SystemTime::now(),
        };

        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.insert(token.clone(), session);
        }

        token
    }

    pub fn get_session(&self, token: &str) -> Option<UserSession> {
        if let Ok(sessions) = self.sessions.lock() {
            sessions.get(token).cloned()
        } else {
            None
        }
    }

    pub fn is_valid_session(&self, token: &str) -> bool {
        if let Ok(sessions) = self.sessions.lock() {
            if let Some(session) = sessions.get(token) {
                // Session expires after 24 hours
                let elapsed = session.created_at.elapsed().unwrap_or_default();
                return elapsed.as_secs() < 86400; // 24 hours
            }
        }
        false
    }

    pub fn remove_session(&self, token: &str) -> bool {
        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.remove(token).is_some()
        } else {
            false
        }
    }
}
