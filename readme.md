# 書籍管理系統 (含用戶認證)

一個使用 Rust 開發的完整書籍管理系統，包含用戶認證、TCP 服務器和 Web 客戶端界面。

## ✨ 新功能特點

- 🔐 **完整用戶認證系統**：用戶註冊、登入、會話管理
- 👥 **多用戶支持**：每個用戶管理自己的書籍收藏
- 🛡️ **權限控制**：管理員和普通用戶角色區分
- 🔑 **安全密碼存儲**：SHA-256 哈希加鹽值加密
- 🎫 **會話管理**：30天有效期，自動清理過期會話
- 📱 **現代化登入界面**：響應式設計，支援註冊和登入

## 原有功能

- ✅ **完整的 CRUD 操作**：新增、查詢、修改、刪除書籍
- 🔄 **防重複提交**：避免用戶快速連續提交相同內容
- 🔍 **強大搜索功能**：支援書名、作者、書摘全文搜索
- 💾 **JSON 持久化存儲**：數據自動保存到 JSON 文件
- 🎨 **現代化 Web 界面**：響應式設計，支援中文顯示
- 🚀 **高性能優化**：Release 模式編譯優化
- 🔒 **併發安全**：多客戶端同時連接支援

## 項目結構

```
book_manager/
├── Cargo.toml           # 項目配置文件（已更新依賴）
├── README.md           # 項目說明文檔
├── src/
│   ├── shared.rs       # 共享模組（數據結構、認證工具）
│   ├── server.rs       # TCP 服務器（含認證邏輯）
│   └── client.rs       # Web 客戶端（含認證 API）
├── static/
│   ├── login.html      # 登入/註冊頁面
│   └── index.html      # 主應用界面
├── books.json          # 書籍數據存儲（運行後生成）
├── users.json          # 用戶數據存儲（運行後生成）
└── sessions.json       # 會話數據存儲（運行後生成）
```

## 認證系統詳解

### 用戶角色
- **管理員 (Admin)**：可以查看和管理所有用戶的書籍
- **普通用戶 (User)**：只能管理自己的書籍收藏

### 安全特性
- **密碼加密**：使用 SHA-256 + 隨機鹽值
- **會話管理**：JWT-like 令牌系統，30天自動過期
- **權限驗證**：每個 API 請求都需要有效令牌
- **自動清理**：定期清理過期會話和請求記錄

### 默認管理員賬戶
- **用戶名**：admin
- **密碼**：admin123
- **權限**：可查看所有用戶書籍，系統管理

## 安裝與運行

### 1. 環境準備

確保您的系統已安裝：
- Rust (推薦版本 1.70+)
- Cargo (通常與 Rust 一起安裝)

### 2. 項目設置

創建新目錄並設置項目結構：

```bash
mkdir book_manager
cd book_manager

# 創建目錄結構
mkdir src static

# 複製所有源代碼文件到對應位置：
# - 更新的 Cargo.toml -> 項目根目錄
# - 更新的 src/shared.rs -> src/
# - 更新的 src/server.rs -> src/
# - 更新的 src/client.rs -> src/
# - static/login.html -> static/
# - 更新的 static/index.html -> static/
```

### 3. 安裝依賴

```bash
cargo build --release
```

新增的依賴包括：
- `sha2`: 密碼哈希加密
- `rand`: 生成隨機鹽值
- `hex`: 十六進制編碼
- `jsonwebtoken`: JWT 令牌處理（可選）
- `base64`: Base64 編碼

### 4. 運行系統

#### 方法一：分別運行（推薦）

**終端 1 - 運行服務器：**
```bash
cargo run --bin server --release
```

首次運行會自動創建默認管理員賬戶。

**終端 2 - 運行客戶端：**
```bash
cargo run --bin client --release
```

#### 方法二：使用腳本運行

**Windows (start.bat)：**
```batch
@echo off
echo 正在啟動書籍管理系統...
start /min cargo run --bin server --release
timeout /t 3 /nobreak >nul
cargo run --bin client --release
```

**Linux/macOS (start.sh)：**
```bash
#!/bin/bash
echo "正在啟動書籍管理系統..."
cargo run --bin server --release &
sleep 3
cargo run --bin client --release
```

### 5. 使用系統

1. **首次訪問**：
   - 打開瀏覽器訪問：http://127.0.0.1:3030
   - 系統會重定向到登入頁面

2. **管理員登入**：
   - 用戶名：`admin`
   - 密碼：`admin123`
   - 管理員可以查看所有用戶的書籍

3. **註冊新用戶**：
   - 點擊「註冊」選項卡
   - 填寫用戶名、郵箱、密碼
   - 註冊成功後自動跳轉到登入

4. **使用應用**：
   - 登入成功後進入主應用界面
   - 每個用戶只能管理自己的書籍
   - 可以修改密碼、登出等操作

## API 接口

### 認證相關
- `POST /api/auth/register` - 用戶註冊
- `POST /api/auth/login` - 用戶登入
- `POST /api/auth/logout` - 用戶登出
- `PUT /api/auth/change-password` - 修改密碼
- `GET /api/auth/user` - 獲取用戶信息

### 書籍管理（需要認證）
- `POST /api/books` - 新增書籍
- `GET /api/books` - 查詢書籍
- `PUT /api/books` - 更新書籍
- `DELETE /api/books` - 刪除書籍

所有書籍相關 API 都需要在 Header 中包含：
```
Authorization: Bearer <token>
```

## 數據存儲

### users.json - 用戶數據
```json
{
  "user_id": {
    "id": "uuid",
    "username": "用戶名",
    "email": "郵箱",
    "password_hash": "密碼哈希",
    "salt": "鹽值",
    "role": "Admin|User",
    "created_at": "創建時間",
    "updated_at": "更新時間",
    "last_login": "最後登入時間",
    "is_active": true
  }
}
```

### books.json - 書籍數據（已更新）
```json
{
  "book_id": {
    "id": "uuid",
    "title": "書名",
    "author": "作者",
    "excerpt": "書摘",
    "owner_id": "所有者用戶ID",
    "created_at": "創建時間",
    "updated_at": "更新時間"
  }
}
```

### sessions.json - 會話數據
```json
{
  "session_id": {
    "id": "uuid",
    "user_id": "用戶ID",
    "token": "會話令牌",
    "created_at": "創建時間",
    "expires_at": "過期時間",
    "is_active": true,
    "user_agent": "用戶代理",
    "ip_address": "IP地址"
  }
}
```

## 安全考慮

### 密碼安全
- 使用 SHA-256 哈希算法
- 每個密碼都有唯一的隨機鹽值
- 原始密碼永不存儲

### 會話安全
- 會話令牌隨機生成，長度64字符
- 30天自動過期機制
- 登出時立即失效
- 定期清理過期會話

### API 安全
- 所有敏感操作都需要認證
- 用戶只能操作自己的數據
- 管理員有額外權限

## 故障排除

### 認證相關問題

**Q: 忘記管理員密碼怎麼辦？**
A: 刪除 `users.json` 文件重啟服務器，會重新創建默認管理員賬戶

**Q: 用戶登入後頁面空白**
A: 檢查瀏覽器控制台是否有認證錯誤，可能需要重新登入

**Q: API 返回認證失敗**
A: 檢查令牌是否有效，可能已過期需要重新登入

### 原有問題

**Q: 服務器啟動失敗，端口被占用**
A: 修改端口號或關閉占用端口的程序

**Q: 數據丟失**
A: 檢查 JSON 文件是否存在且有讀寫權限

## 開發指南

### 添加新的認證功能

1. **在 Message 枚舉中添加新類型**
2. **在服務器端實現處理邏輯**
3. **在客戶端添加對應 API**
4. **更新前端界面**

### 自定義用戶角色

在 `shared.rs` 中的 `UserRole` 枚舉添加新角色：

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    Admin,
    User,
    Moderator, // 新角色
}
```

### 修改會話過期時間

在 `constants` 模組中修改：

```rust
pub const SESSION_EXPIRE_DAYS: i64 = 7; // 改為7天
```

## 版本更新

### v2.0.0 (當前版本)
- ✅ 添加完整用戶認證系統
- ✅ 多用戶支持和權限控制
- ✅ 安全密碼存儲和會話管理
- ✅ 現代化登入界面
- ✅ 默認管理員賬戶

### v1.0.0 (原版本)
- ✅ 基本書籍 CRUD 操作
- ✅ 搜索和防重複功能
- ✅ JSON 數據存儲

## 系統要求

- **最小記憶體**：256MB（增加了認證數據）
- **硬盤空間**：100MB（包含新依賴）
- **網絡**：本地迴環接口
- **作業系統**：Windows 10+, macOS 10.15+, Linux

## 授權協議

本項目採用 MIT 授權協議。

## 貢獻指南

歡迎提交 Issue 和 Pull Request！

1. Fork 本項目
2. 創建特性分支 (`git checkout -b feature/AuthSystem`)
3. 提交更改 (`git commit -m 'Add authentication system'`)
4. 推送到分支 (`git push origin feature/AuthSystem`)
5. 創建 Pull Request

---

**開發者：** [您的名字]  
**最後更新：** 2024年8月  
**版本：** 2.0.0 (含認證系統)

## 演示賬戶

為了方便測試，系統提供以下演示賬戶：

**管理員賬戶：**
- 用戶名：admin
- 密碼：admin123
- 權限：可查看和管理所有用戶的書籍

**建議測試流程：**
1. 使用管理員賬戶登入查看系統功能
2. 註冊新的普通用戶賬戶
3. 分別測試不同角色的權限差異
4. 測試修改密碼、登出等功能