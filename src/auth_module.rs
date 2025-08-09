use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;

/// 用戶資料結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub salt: String,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub is_active: bool,
}

/// 用戶角色
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    Admin,
    User,
}

/// 會話資料結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub token: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
}

/// 認證請求結構
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

/// 認證響應結構
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub token: Option<String>,
    pub user: Option<UserInfo>,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub email: String,
    pub role: UserRole,
    pub last_login: Option<DateTime<Utc>>,
}

/// 認證工具函數
pub mod auth_utils {
    use super::*;
    use sha2::{Sha256, Digest};
    use rand::{Rng, thread_rng};
    use std::sync::{Arc, Mutex};
    use hex;

    pub type UserStorage = Arc<Mutex<HashMap<String, User>>>;
    pub type SessionStorage = Arc<Mutex<HashMap<String, Session>>>;

    /// 生成隨機鹽值
    pub fn generate_salt() -> String {
        let mut rng = thread_rng();
        let salt: [u8; 32] = rng.gen();
        hex::encode(salt)
    }

    /// 生成密碼哈希
    pub fn hash_password(password: &str, salt: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        hasher.update(salt.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// 驗證密碼
    pub fn verify_password(password: &str, hash: &str, salt: &str) -> bool {
        let computed_hash = hash_password(password, salt);
        computed_hash == hash
    }

    /// 生成會話令牌
    pub fn generate_token() -> String {
        Uuid::new_v4().to_string().replace("-", "")
    }

    /// 驗證用戶名格式
    pub fn validate_username(username: &str) -> Result<(), String> {
        if username.len() < 3 {
            return Err("用戶名至少需要3個字符".to_string());
        }
        if username.len() > 20 {
            return Err("用戶名不能超過20個字符".to_string());
        }
        if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Err("用戶名只能包含字母、數字和下劃線".to_string());
        }
        Ok(())
    }

    /// 驗證郵箱格式
    pub fn validate_email(email: &str) -> Result<(), String> {
        if !email.contains('@') || !email.contains('.') {
            return Err("郵箱格式無效".to_string());
        }
        if email.len() > 100 {
            return Err("郵箱長度不能超過100個字符".to_string());
        }
        Ok(())
    }

    /// 驗證密碼強度
    pub fn validate_password(password: &str) -> Result<(), String> {
        if password.len() < 6 {
            return Err("密碼至少需要6個字符".to_string());
        }
        if password.len() > 50 {
            return Err("密碼不能超過50個字符".to_string());
        }
        
        let has_letter = password.chars().any(|c| c.is_alphabetic());
        let has_digit = password.chars().any(|c| c.is_numeric());
        
        if !has_letter || !has_digit {
            return Err("密碼必須包含至少一個字母和一個數字".to_string());
        }
        
        Ok(())
    }

    /// 創建新用戶
    pub fn create_user(
        username: &str,
        email: &str,
        password: &str,
        role: UserRole,
    ) -> Result<User, String> {
        validate_username(username)?;
        validate_email(email)?;
        validate_password(password)?;

        let salt = generate_salt();
        let password_hash = hash_password(password, &salt);

        Ok(User {
            id: Uuid::new_v4().to_string(),
            username: username.to_string(),
            email: email.to_string(),
            password_hash,
            salt,
            role,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            last_login: None,
            is_active: true,
        })
    }

    /// 創建新會話
    pub fn create_session(
        user_id: &str,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> Session {
        let now = Utc::now();
        let expires_at = now + chrono::Duration::days(30); // 30天後過期

        Session {
            id: Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            token: generate_token(),
            created_at: now,
            expires_at,
            is_active: true,
            user_agent,
            ip_address,
        }
    }

    /// 檢查會話是否有效
    pub fn is_session_valid(session: &Session) -> bool {
        session.is_active && Utc::now() < session.expires_at
    }

    /// 檢查用戶名是否已存在
    pub fn username_exists(users: &HashMap<String, User>, username: &str) -> bool {
        users.values().any(|user| user.username.eq_ignore_ascii_case(username))
    }

    /// 檢查郵箱是否已存在
    pub fn email_exists(users: &HashMap<String, User>, email: &str) -> bool {
        users.values().any(|user| user.email.eq_ignore_ascii_case(email))
    }

    /// 通過用戶名查找用戶
    pub fn find_user_by_username<'a>(users: &'a HashMap<String, User>, username: &str) -> Option<&'a User> {
        users.values().find(|user| user.username.eq_ignore_ascii_case(username))
    }

    /// 通過會話令牌查找會話
    pub fn find_session_by_token<'a>(sessions: &'a HashMap<String, Session>, token: &str) -> Option<&'a Session> {
        sessions.values().find(|session| session.token == token)
    }

    /// 清理過期會話
    pub fn cleanup_expired_sessions(sessions: &mut HashMap<String, Session>) {
        let now = Utc::now();
        sessions.retain(|_, session| session.expires_at > now);
    }

    /// 轉換用戶為用戶信息
    pub fn user_to_info(user: &User) -> UserInfo {
        UserInfo {
            id: user.id.clone(),
            username: user.username.clone(),
            email: user.email.clone(),
            role: user.role.clone(),
            last_login: user.last_login,
        }
    }

    /// 檢查用戶權限
    pub fn has_permission(user_role: &UserRole, required_role: &UserRole) -> bool {
        match (user_role, required_role) {
            (UserRole::Admin, _) => true,
            (UserRole::User, UserRole::User) => true,
            _ => false,
        }
    }
}