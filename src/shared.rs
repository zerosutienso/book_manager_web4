use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 書籍資料結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: String,
    pub excerpt: String,
    pub owner_id: String,  // 新增：書籍所有者ID
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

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

/// 客戶端與服務器之間的訊息協議
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum Message {
    /// 用戶註冊
    Register { 
        username: String, 
        email: String, 
        password: String,
        confirm_password: String,
    },
    /// 用戶登入
    Login { 
        username: String, 
        password: String 
    },
    /// 用戶登出
    Logout { 
        token: String 
    },
    /// 修改密碼
    ChangePassword {
        token: String,
        old_password: String,
        new_password: String,
        confirm_password: String,
    },
    /// 新增書籍請求
    Add { 
        token: String,
        title: String, 
        author: String, 
        excerpt: String 
    },
    /// 查詢書籍請求
    Query { 
        token: String,
        query: Option<String> 
    },
    /// 刪除書籍請求
    Delete { 
        token: String,
        id: String 
    },
    /// 更新書籍請求
    Update { 
        token: String,
        id: String, 
        title: Option<String>, 
        author: Option<String>, 
        excerpt: Option<String> 
    },
    /// 獲取用戶資料
    GetUserInfo {
        token: String,
    },
    /// 服務器響應
    Response { 
        success: bool, 
        data: Option<serde_json::Value>, 
        message: String 
    },
    /// 認證響應
    AuthResponse {
        success: bool,
        message: String,
        token: Option<String>,
        user: Option<UserInfo>,
    },
}

/// Web API 請求結構
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

#[derive(Debug, Deserialize)]
pub struct AddBookRequest {
    pub title: String,
    pub author: String,
    pub excerpt: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBookRequest {
    pub id: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub excerpt: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteBookRequest {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    pub query: Option<String>,
}

/// 用戶信息結構
#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub email: String,
    pub role: UserRole,
    pub last_login: Option<DateTime<Utc>>,
}

/// 常數定義
pub mod constants {
    /// TCP 服務器地址
    pub const SERVER_ADDRESS: &str = "127.0.0.1:8080";
    
    /// Web 客戶端地址
    pub const CLIENT_ADDRESS: ([u8; 4], u16) = ([127, 0, 0, 1], 3030);
    
    /// 書籍數據存儲文件名
    pub const BOOKS_STORAGE_FILE: &str = "books.json";
    
    /// 用戶數據存儲文件名
    pub const USERS_STORAGE_FILE: &str = "users.json";
    
    /// 會話數據存儲文件名
    pub const SESSIONS_STORAGE_FILE: &str = "sessions.json";
    
    /// 重複請求檢查時間間隔（秒）
    pub const DUPLICATE_CHECK_INTERVAL: i64 = 10;
    
    /// 請求歷史清理時間（分鐘）
    pub const REQUEST_HISTORY_CLEANUP_MINUTES: i64 = 5;
    
    /// 會話過期時間（天）
    pub const SESSION_EXPIRE_DAYS: i64 = 30;
}

/// 工具函數
pub mod utils {
    use super::*;
    use std::collections::HashMap;
    use sha2::{Sha256, Digest};
    use rand::{Rng, thread_rng};
    use uuid::Uuid;
    
    /// 生成請求唯一標識符
    pub fn generate_request_key(title: &str, author: &str, excerpt: &str) -> String {
        format!("{}|{}|{}", title, author, excerpt)
    }
    
    /// 檢查是否為重複請求
    pub fn is_duplicate_request(
        history: &std::sync::Arc<std::sync::Mutex<HashMap<String, DateTime<Utc>>>>,
        key: &str,
    ) -> bool {
        let mut hist = history.lock().unwrap();
        let now = Utc::now();
        
        // 清理過期的請求記錄
        hist.retain(|_, timestamp| {
            now.signed_duration_since(*timestamp).num_minutes() < constants::REQUEST_HISTORY_CLEANUP_MINUTES
        });
        
        // 檢查是否在指定時間內有相同請求
        if let Some(last_time) = hist.get(key) {
            if now.signed_duration_since(*last_time).num_seconds() < constants::DUPLICATE_CHECK_INTERVAL {
                return true;
            }
        }
        
        hist.insert(key.to_string(), now);
        false
    }
    
    /// 驗證書籍數據是否有效
    pub fn validate_book_data(title: &str, author: &str) -> Result<(), String> {
        if title.trim().is_empty() {
            return Err("書名不能為空".to_string());
        }
        
        if author.trim().is_empty() {
            return Err("作者不能為空".to_string());
        }
        
        if title.len() > 200 {
            return Err("書名長度不能超過200字符".to_string());
        }
        
        if author.len() > 100 {
            return Err("作者名長度不能超過100字符".to_string());
        }
        
        Ok(())
    }
    
    /// 檢查書籍是否重複（針對特定用戶）
    pub fn is_book_duplicate(books: &HashMap<String, Book>, title: &str, author: &str, owner_id: &str) -> bool {
        books.values().any(|book| {
            book.owner_id == owner_id &&
            book.title.eq_ignore_ascii_case(title) && 
            book.author.eq_ignore_ascii_case(author)
        })
    }
    
    /// 搜索書籍（針對特定用戶）
    pub fn search_books(books: &HashMap<String, Book>, query: &str, owner_id: Option<&str>) -> Vec<Book> {
        let search_term = query.to_lowercase();
        let mut results: Vec<Book> = books
            .values()
            .filter(|book| {
                // 如果指定了owner_id，只返回該用戶的書籍
                let owner_match = match owner_id {
                    Some(id) => book.owner_id == id,
                    None => true, // 管理員可以看到所有書籍
                };
                
                owner_match && (
                    book.title.to_lowercase().contains(&search_term)
                        || book.author.to_lowercase().contains(&search_term)
                        || book.excerpt.to_lowercase().contains(&search_term)
                )
            })
            .cloned()
            .collect();
        
        // 按更新時間排序，最新的在前
        results.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        results
    }
    
    /// 獲取用戶的所有書籍
    pub fn get_user_books(books: &HashMap<String, Book>, owner_id: &str) -> Vec<Book> {
        let mut results: Vec<Book> = books
            .values()
            .filter(|book| book.owner_id == owner_id)
            .cloned()
            .collect();
        
        results.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        results
    }
    
    /// 格式化日期時間
    pub fn format_datetime(dt: &DateTime<Utc>) -> String {
        dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()
    }
    
    // === 認證相關工具函數 ===
    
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
        let expires_at = now + chrono::Duration::days(constants::SESSION_EXPIRE_DAYS);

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
    
    /// 驗證會話並獲取用戶
    pub fn authenticate_user<'a>(
        users: &'a HashMap<String, User>,
        sessions: &HashMap<String, Session>,
        token: &str,
    ) -> Option<&'a User> {
        if let Some(session) = find_session_by_token(sessions, token) {
            if is_session_valid(session) {
                return users.get(&session.user_id);
            }
        }
        None
    }
}