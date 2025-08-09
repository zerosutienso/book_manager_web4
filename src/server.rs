mod shared;

use shared::{Book, User, Session, UserRole, Message, constants, utils};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use chrono::Utc;
use uuid::Uuid;

type BookStorage = Arc<Mutex<HashMap<String, Book>>>;
type UserStorage = Arc<Mutex<HashMap<String, User>>>;
type SessionStorage = Arc<Mutex<HashMap<String, Session>>>;

fn load_books() -> HashMap<String, Book> {
    match fs::read_to_string(constants::BOOKS_STORAGE_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn load_users() -> HashMap<String, User> {
    match fs::read_to_string(constants::USERS_STORAGE_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => {
            // 創建默認管理員賬戶
            let mut users = HashMap::new();
            if let Ok(admin) = utils::create_user(
                "admin",
                "admin@example.com", 
                "admin123",
                UserRole::Admin
            ) {
                users.insert(admin.id.clone(), admin);
                println!("創建默認管理員賬戶: admin / admin123");
            }
            users
        }
    }
}

fn load_sessions() -> HashMap<String, Session> {
    match fs::read_to_string(constants::SESSIONS_STORAGE_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn save_books(books: &HashMap<String, Book>) {
    if let Ok(json) = serde_json::to_string_pretty(books) {
        let _ = fs::write(constants::BOOKS_STORAGE_FILE, json);
    }
}

fn save_users(users: &HashMap<String, User>) {
    if let Ok(json) = serde_json::to_string_pretty(users) {
        let _ = fs::write(constants::USERS_STORAGE_FILE, json);
    }
}

fn save_sessions(sessions: &HashMap<String, Session>) {
    if let Ok(json) = serde_json::to_string_pretty(sessions) {
        let _ = fs::write(constants::SESSIONS_STORAGE_FILE, json);
    }
}

fn handle_client(
    mut stream: TcpStream, 
    book_storage: BookStorage,
    user_storage: UserStorage,
    session_storage: SessionStorage,
) {
    let peer_addr = stream.peer_addr().unwrap_or_else(|_| "unknown".parse().unwrap());
    println!("新客戶端連接: {}", peer_addr);

    let reader = BufReader::new(stream.try_clone().unwrap());
    
    for line in reader.lines() {
        match line {
            Ok(message) => {
                if message.trim().is_empty() {
                    continue;
                }

                let response = match serde_json::from_str::<Message>(&message) {
                    Ok(msg) => handle_message(
                        msg, 
                        &book_storage, 
                        &user_storage, 
                        &session_storage,
                        Some(peer_addr.to_string())
                    ),
                    Err(e) => Message::Response {
                        success: false,
                        data: None,
                        message: format!("JSON 解析錯誤: {}", e),
                    },
                };

                if let Ok(response_json) = serde_json::to_string(&response) {
                    if let Err(e) = writeln!(stream, "{}", response_json) {
                        println!("發送響應失敗 {}: {}", peer_addr, e);
                        break;
                    }
                } else {
                    println!("序列化響應失敗");
                }
            }
            Err(e) => {
                println!("讀取客戶端消息失敗 {}: {}", peer_addr, e);
                break;
            }
        }
    }

    println!("客戶端斷開連接: {}", peer_addr);
}

fn handle_message(
    message: Message, 
    book_storage: &BookStorage,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
    client_ip: Option<String>,
) -> Message {
    match message {
        Message::Register { username, email, password, confirm_password } => {
            handle_register(username, email, password, confirm_password, user_storage)
        }
        
        Message::Login { username, password } => {
            handle_login(username, password, user_storage, session_storage, client_ip)
        }
        
        Message::Logout { token } => {
            handle_logout(token, session_storage)
        }
        
        Message::ChangePassword { token, old_password, new_password, confirm_password } => {
            handle_change_password(token, old_password, new_password, confirm_password, user_storage, session_storage)
        }
        
        Message::GetUserInfo { token } => {
            handle_get_user_info(token, user_storage, session_storage)
        }
        
        Message::Add { token, title, author, excerpt } => {
            handle_add_book(token, title, author, excerpt, book_storage, user_storage, session_storage)
        }
        
        Message::Query { token, query } => {
            handle_query_books(token, query, book_storage, user_storage, session_storage)
        }
        
        Message::Delete { token, id } => {
            handle_delete_book(token, id, book_storage, user_storage, session_storage)
        }
        
        Message::Update { token, id, title, author, excerpt } => {
            handle_update_book(token, id, title, author, excerpt, book_storage, user_storage, session_storage)
        }
        
        _ => Message::Response {
            success: false,
            data: None,
            message: "不支援的操作".to_string(),
        },
    }
}

fn handle_register(
    username: String,
    email: String,
    password: String,
    confirm_password: String,
    user_storage: &UserStorage,
) -> Message {
    // 驗證密碼確認
    if password != confirm_password {
        return Message::AuthResponse {
            success: false,
            message: "密碼確認不一致".to_string(),
            token: None,
            user: None,
        };
    }
    
    let mut users = user_storage.lock().unwrap();
    
    // 檢查用戶名是否已存在
    if utils::username_exists(&users, &username) {
        return Message::AuthResponse {
            success: false,
            message: "用戶名已存在".to_string(),
            token: None,
            user: None,
        };
    }
    
    // 檢查郵箱是否已存在
    if utils::email_exists(&users, &email) {
        return Message::AuthResponse {
            success: false,
            message: "郵箱已被註冊".to_string(),
            token: None,
            user: None,
        };
    }
    
    // 創建新用戶
    match utils::create_user(&username, &email, &password, UserRole::User) {
        Ok(user) => {
            let user_info = utils::user_to_info(&user);
            let user_id = user.id.clone();
            users.insert(user_id, user);
            save_users(&users);
            
            Message::AuthResponse {
                success: true,
                message: "註冊成功".to_string(),
                token: None,
                user: Some(user_info),
            }
        }
        Err(error) => Message::AuthResponse {
            success: false,
            message: error,
            token: None,
            user: None,
        }
    }
}

fn handle_login(
    username: String,
    password: String,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
    client_ip: Option<String>,
) -> Message {
    let mut users = user_storage.lock().unwrap();
    let mut sessions = session_storage.lock().unwrap();
    
    // 清理過期會話
    utils::cleanup_expired_sessions(&mut sessions);
    
    // 查找用戶並克隆必要的數據以避免借用衝突
    let user_data = if let Some(user) = utils::find_user_by_username(&users, &username) {
        Some((user.id.clone(), user.is_active, user.password_hash.clone(), user.salt.clone()))
    } else {
        None
    };
    
    if let Some((user_id, is_active, password_hash, salt)) = user_data {
        if !is_active {
            return Message::AuthResponse {
                success: false,
                message: "賬戶已被停用".to_string(),
                token: None,
                user: None,
            };
        }
        
        // 驗證密碼
        if utils::verify_password(&password, &password_hash, &salt) {
            // 創建新會話
            let session = utils::create_session(&user_id, None, client_ip);
            let token = session.token.clone();
            
            // 更新用戶最後登入時間
            if let Some(user_mut) = users.get_mut(&user_id) {
                user_mut.last_login = Some(Utc::now());
                save_users(&users);
            }
            
            // 獲取用戶信息
            let user_info = if let Some(user) = users.get(&user_id) {
                utils::user_to_info(user)
            } else {
                return Message::AuthResponse {
                    success: false,
                    message: "用戶數據錯誤".to_string(),
                    token: None,
                    user: None,
                };
            };
            
            sessions.insert(session.id.clone(), session);
            save_sessions(&sessions);
            
            Message::AuthResponse {
                success: true,
                message: "登入成功".to_string(),
                token: Some(token),
                user: Some(user_info),
            }
        } else {
            Message::AuthResponse {
                success: false,
                message: "密碼錯誤".to_string(),
                token: None,
                user: None,
            }
        }
    } else {
        Message::AuthResponse {
            success: false,
            message: "用戶不存在".to_string(),
            token: None,
            user: None,
        }
    }
}

fn handle_logout(token: String, session_storage: &SessionStorage) -> Message {
    let mut sessions = session_storage.lock().unwrap();
    
    // 查找會話並克隆 ID 以避免借用衝突
    let session_id = if let Some(session) = utils::find_session_by_token(&sessions, &token) {
        Some(session.id.clone())
    } else {
        None
    };
    
    if let Some(id) = session_id {
        if let Some(session_mut) = sessions.get_mut(&id) {
            session_mut.is_active = false;
            save_sessions(&sessions);
            
            return Message::Response {
                success: true,
                data: None,
                message: "登出成功".to_string(),
            };
        }
    }
    
    Message::Response {
        success: false,
        data: None,
        message: "無效的會話".to_string(),
    }
}

fn handle_change_password(
    token: String,
    old_password: String,
    new_password: String,
    confirm_password: String,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    if new_password != confirm_password {
        return Message::Response {
            success: false,
            data: None,
            message: "新密碼確認不一致".to_string(),
        };
    }
    
    let mut users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    
    // 先驗證用戶並克隆必要數據以避免借用衝突
    let user_data = if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        Some((user.id.clone(), user.password_hash.clone(), user.salt.clone()))
    } else {
        None
    };
    
    if let Some((user_id, password_hash, salt)) = user_data {
        // 驗證舊密碼
        if !utils::verify_password(&old_password, &password_hash, &salt) {
            return Message::Response {
                success: false,
                data: None,
                message: "舊密碼錯誤".to_string(),
            };
        }
        
        // 驗證新密碼
        if let Err(error) = utils::validate_password(&new_password) {
            return Message::Response {
                success: false,
                data: None,
                message: error,
            };
        }
        
        // 更新密碼
        if let Some(user_mut) = users.get_mut(&user_id) {
            let new_salt = utils::generate_salt();
            user_mut.password_hash = utils::hash_password(&new_password, &new_salt);
            user_mut.salt = new_salt;
            user_mut.updated_at = Utc::now();
            save_users(&users);
            
            return Message::Response {
                success: true,
                data: None,
                message: "密碼修改成功".to_string(),
            };
        }
    }
    
    Message::Response {
        success: false,
        data: None,
        message: "認證失敗".to_string(),
    }
}

fn handle_get_user_info(
    token: String,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    let users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    
    if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        let user_info = utils::user_to_info(user);
        Message::Response {
            success: true,
            data: Some(serde_json::to_value(&user_info).unwrap()),
            message: "獲取用戶資料成功".to_string(),
        }
    } else {
        Message::Response {
            success: false,
            data: None,
            message: "認證失敗".to_string(),
        }
    }
}

fn handle_add_book(
    token: String,
    title: String,
    author: String,
    excerpt: String,
    book_storage: &BookStorage,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    let users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    let mut books = book_storage.lock().unwrap();
    
    if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        // 驗證輸入數據
        if let Err(error_msg) = utils::validate_book_data(&title, &author) {
            return Message::Response {
                success: false,
                data: None,
                message: error_msg,
            };
        }
        
        // 檢查重複（針對當前用戶）
        if utils::is_book_duplicate(&books, &title, &author, &user.id) {
            return Message::Response {
                success: false,
                data: None,
                message: "您已經添加過這本書了！".to_string(),
            };
        }
        
        let book = Book {
            id: Uuid::new_v4().to_string(),
            title: title.clone(),
            author: author.clone(),
            excerpt: excerpt.clone(),
            owner_id: user.id.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        
        let book_id = book.id.clone();
        books.insert(book_id.clone(), book.clone());
        save_books(&books);
        
        Message::Response {
            success: true,
            data: Some(serde_json::to_value(&book).unwrap()),
            message: format!("成功新增書籍: {}", title),
        }
    } else {
        Message::Response {
            success: false,
            data: None,
            message: "認證失敗，請重新登入".to_string(),
        }
    }
}

fn handle_query_books(
    token: String,
    query: Option<String>,
    book_storage: &BookStorage,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    let users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    let books = book_storage.lock().unwrap();
    
    if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        let results = if let Some(search_term) = query {
            let owner_id = match user.role {
                UserRole::Admin => None, // 管理員可以搜索所有書籍
                UserRole::User => Some(user.id.as_str()), // 普通用戶只能搜索自己的書籍
            };
            utils::search_books(&books, &search_term, owner_id)
        } else {
            match user.role {
                UserRole::Admin => {
                    // 管理員可以看到所有書籍
                    let mut all_books: Vec<Book> = books.values().cloned().collect();
                    all_books.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                    all_books
                }
                UserRole::User => {
                    // 普通用戶只能看到自己的書籍
                    utils::get_user_books(&books, &user.id)
                }
            }
        };
        
        Message::Response {
            success: true,
            data: Some(serde_json::to_value(&results).unwrap()),
            message: format!("找到 {} 本書", results.len()),
        }
    } else {
        Message::Response {
            success: false,
            data: None,
            message: "認證失敗，請重新登入".to_string(),
        }
    }
}

fn handle_delete_book(
    token: String,
    id: String,
    book_storage: &BookStorage,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    let users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    let mut books = book_storage.lock().unwrap();
    
    if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        if let Some(book) = books.get(&id) {
            // 檢查權限：只有書籍所有者或管理員可以刪除
            if book.owner_id == user.id || user.role == UserRole::Admin {
                let book_title = book.title.clone();
                books.remove(&id);
                save_books(&books);
                
                Message::Response {
                    success: true,
                    data: None,
                    message: format!("成功刪除書籍: {}", book_title),
                }
            } else {
                Message::Response {
                    success: false,
                    data: None,
                    message: "您沒有權限刪除這本書".to_string(),
                }
            }
        } else {
            Message::Response {
                success: false,
                data: None,
                message: "找不到指定的書籍".to_string(),
            }
        }
    } else {
        Message::Response {
            success: false,
            data: None,
            message: "認證失敗，請重新登入".to_string(),
        }
    }
}

fn handle_update_book(
    token: String,
    id: String,
    title: Option<String>,
    author: Option<String>,
    excerpt: Option<String>,
    book_storage: &BookStorage,
    user_storage: &UserStorage,
    session_storage: &SessionStorage,
) -> Message {
    let users = user_storage.lock().unwrap();
    let sessions = session_storage.lock().unwrap();
    let mut books = book_storage.lock().unwrap();
    
    if let Some(user) = utils::authenticate_user(&users, &sessions, &token) {
        if let Some(book) = books.get_mut(&id) {
            // 檢查權限：只有書籍所有者或管理員可以編輯
            if book.owner_id == user.id || user.role == UserRole::Admin {
                // 驗證更新數據
                let new_title = title.as_deref().unwrap_or(&book.title);
                let new_author = author.as_deref().unwrap_or(&book.author);
                
                if let Err(error_msg) = utils::validate_book_data(new_title, new_author) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: error_msg,
                    };
                }
                
                if let Some(new_title) = title {
                    book.title = new_title;
                }
                if let Some(new_author) = author {
                    book.author = new_author;
                }
                if let Some(new_excerpt) = excerpt {
                    book.excerpt = new_excerpt;
                }
                book.updated_at = Utc::now();
                
                let updated_book = book.clone();
                save_books(&books);
                
                Message::Response {
                    success: true,
                    data: Some(serde_json::to_value(&updated_book).unwrap()),
                    message: "成功更新書籍".to_string(),
                }
            } else {
                Message::Response {
                    success: false,
                    data: None,
                    message: "您沒有權限編輯這本書".to_string(),
                }
            }
        } else {
            Message::Response {
                success: false,
                data: None,
                message: "找不到指定的書籍".to_string(),
            }
        }
    } else {
        Message::Response {
            success: false,
            data: None,
            message: "認證失敗，請重新登入".to_string(),
        }
    }
}

fn main() -> io::Result<()> {
    println!("正在啟動書籍管理服務器...");
    
    let book_storage = Arc::new(Mutex::new(load_books()));
    let user_storage = Arc::new(Mutex::new(load_users()));
    let session_storage = Arc::new(Mutex::new(load_sessions()));
    
    let listener = TcpListener::bind(constants::SERVER_ADDRESS)?;
    
    println!("服務器運行在 {}", constants::SERVER_ADDRESS);
    println!("等待客戶端連接...");
    
    // 定期清理過期會話
    {
        let session_storage_clone = Arc::clone(&session_storage);
        thread::spawn(move || {
            loop {
                thread::sleep(std::time::Duration::from_secs(3600)); // 每小時清理一次
                let mut sessions = session_storage_clone.lock().unwrap();
                let before_count = sessions.len();
                utils::cleanup_expired_sessions(&mut sessions);
                let after_count = sessions.len();
                if before_count > after_count {
                    println!("清理了 {} 個過期會話", before_count - after_count);
                    save_sessions(&sessions);
                }
            }
        });
    }
    
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let book_storage_clone = Arc::clone(&book_storage);
                let user_storage_clone = Arc::clone(&user_storage);
                let session_storage_clone = Arc::clone(&session_storage);
                
                thread::spawn(move || {
                    handle_client(stream, book_storage_clone, user_storage_clone, session_storage_clone);
                });
            }
            Err(e) => {
                println!("連接失敗: {}", e);
            }
        }
    }
    
    Ok(())
}