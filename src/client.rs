mod shared;

use shared::{Book, Message, AddBookRequest, UpdateBookRequest, DeleteBookRequest, QueryRequest, 
            RegisterRequest, LoginRequest, ChangePasswordRequest, constants, utils};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use tokio::net::TcpStream;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use warp::Filter;
use chrono::{DateTime, Utc};

type RequestHistory = Arc<Mutex<HashMap<String, chrono::DateTime<Utc>>>>;

async fn send_message_to_server(message: Message) -> Result<Message, Box<dyn std::error::Error + Send + Sync>> {
    let mut stream = TcpStream::connect(constants::SERVER_ADDRESS).await?;
    let message_json = serde_json::to_string(&message)?;

    stream.write_all(format!("{}\n", message_json).as_bytes()).await?;

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response).await?;

    let response: Message = serde_json::from_str(&response)?;
    Ok(response)
}

// 從請求頭中提取認證令牌
fn extract_token(headers: &warp::http::HeaderMap) -> Option<String> {
    headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|auth| {
            if auth.starts_with("Bearer ") {
                Some(auth[7..].to_string())
            } else {
                None
            }
        })
}

// 認證處理器
async fn register_handler(register: RegisterRequest) -> Result<impl warp::Reply, Infallible> {
    let message = Message::Register {
        username: register.username,
        email: register.email,
        password: register.password,
        confirm_password: register.confirm_password,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn get_user_info_handler(headers: warp::http::HeaderMap) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::GetUserInfo { token };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌"
        });
        Ok(warp::reply::json(&error_response))
    }
}

async fn add_book_handler(
    book: AddBookRequest,
    headers: warp::http::HeaderMap,
    history: RequestHistory,
) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let request_key = utils::generate_request_key(&book.title, &book.author, &book.excerpt);

        if utils::is_duplicate_request(&history, &request_key) {
            let response = serde_json::json!({
                "success": false,
                "message": "請求太頻繁，請稍後再試"
            });
            return Ok(warp::reply::json(&response));
        }

        // 驗證輸入數據
        if let Err(error_msg) = utils::validate_book_data(&book.title, &book.author) {
            let response = serde_json::json!({
                "success": false,
                "message": error_msg
            });
            return Ok(warp::reply::json(&response));
        }

        let message = Message::Add {
            token,
            title: book.title,
            author: book.author,
            excerpt: book.excerpt,
        };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌，請重新登入"
        });
        Ok(warp::reply::json(&error_response))
    }
}

async fn query_books_handler(
    query: QueryRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::Query { 
            token,
            query: query.query 
        };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌，請重新登入"
        });
        Ok(warp::reply::json(&error_response))
    }
}

async fn update_book_handler(
    update: UpdateBookRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::Update {
            token,
            id: update.id,
            title: update.title,
            author: update.author,
            excerpt: update.excerpt,
        };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌，請重新登入"
        });
        Ok(warp::reply::json(&error_response))
    }
}

async fn delete_book_handler(
    delete: DeleteBookRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::Delete { 
            token,
            id: delete.id 
        };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌，請重新登入"
        });
        Ok(warp::reply::json(&error_response))
    }
}

#[tokio::main]
async fn main() {
    println!("正在啟動書籍管理客戶端 Web 服務器...");

    let request_history: RequestHistory = Arc::new(Mutex::new(HashMap::new()));

    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type", "authorization"])
        .allow_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"]);

    // 靜態文件服務
    let static_files = warp::path("static")
        .and(warp::fs::dir("static"));

    // 主頁 - 重定向到登入頁面
    let index = warp::path::end()
        .and(warp::get())
        .and(warp::fs::file("static/login.html"));

    // 應用主頁面
    let app = warp::path("app")
        .and(warp::get())
        .and(warp::fs::file("static/index.html"));

    // 認證 API 路由
    let register = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("register"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(register_handler);

    let login = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("login"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(login_handler);

    let logout = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("logout"))
        .and(warp::post())
        .and(warp::header::headers_cloned())
        .and_then(logout_handler);

    let change_password = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("change-password"))
        .and(warp::put())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and_then(change_password_handler);

    let user_info = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("user"))
        .and(warp::get())
        .and(warp::header::headers_cloned())
        .and_then(get_user_info_handler);

    // 書籍 API 路由
    let add_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::post())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and(warp::any().map(move || request_history.clone()))
        .and_then(add_book_handler);

    let query_books = warp::path("api")
        .and(warp::path("books"))
        .and(warp::get())
        .and(warp::query::<QueryRequest>())
        .and(warp::header::headers_cloned())
        .and_then(query_books_handler);

    let update_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::put())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and_then(update_book_handler);

    let delete_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::delete())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and_then(delete_book_handler);

    let routes = static_files
        .or(index)
        .or(app)
        .or(register)
        .or(login)
        .or(logout)
        .or(change_password)
        .or(user_info)
        .or(add_book)
        .or(query_books)
        .or(update_book)
        .or(delete_book)
        .with(cors);

    println!("Web 客戶端運行在 http://{}.{}.{}.{}:{}",
             constants::CLIENT_ADDRESS.0[0],
             constants::CLIENT_ADDRESS.0[1],
             constants::CLIENT_ADDRESS.0[2],
             constants::CLIENT_ADDRESS.0[3],
             constants::CLIENT_ADDRESS.1);
    println!("請在瀏覽器中打開 http://{}.{}.{}.{}:{} 來使用書籍管理系統",
             constants::CLIENT_ADDRESS.0[0],
             constants::CLIENT_ADDRESS.0[1],
             constants::CLIENT_ADDRESS.0[2],
             constants::CLIENT_ADDRESS.0[3],
             constants::CLIENT_ADDRESS.1);

    warp::serve(routes)
        .run(constants::CLIENT_ADDRESS)
        .await;
}

async fn login_handler(login: LoginRequest) -> Result<impl warp::Reply, Infallible> {
    let message = Message::Login {
        username: login.username,
        password: login.password,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn logout_handler(headers: warp::http::HeaderMap) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::Logout { token };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌"
        });
        Ok(warp::reply::json(&error_response))
    }
}

async fn change_password_handler(
    change_password: ChangePasswordRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token(&headers) {
        let message = Message::ChangePassword {
            token,
            old_password: change_password.old_password,
            new_password: change_password.new_password,
            confirm_password: change_password.confirm_password,
        };

        match send_message_to_server(message).await {
            Ok(response) => Ok(warp::reply::json(&response)),
            Err(e) => {
                let error_response = serde_json::json!({
                    "success": false,
                    "message": format!("服務器通訊錯誤: {}", e)
                });
                Ok(warp::reply::json(&error_response))
            }
        }
    } else {
        let error_response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌"
        });
        Ok(warp::reply::json(&error_response))
    }
}