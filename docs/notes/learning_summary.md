# Kiến Thức Lập Trình Rust Backend (Enterprise Standard)

Tổng hợp các kiến thức đã học trong buổi làm việc hôm nay về dự án `permission_deep`.

## 1. Cấu Trúc Dự Án Chuẩn Doanh Nghiệp (Project Structure)
Mô hình Layered Architecture (Kiến trúc phân tầng) giúp dự án dễ mở rộng và bảo trì.

- **`src/lib.rs`**: "Trái tim" khai báo modules. Giúp tách biệt logic code khỏi `main.rs`.
- **`src/main.rs`**: Chỉ chứa logic khởi chạy (bootstrap), đọc config và chạy server.
- **`models/`**: Entity ánh xạ Database (SQLx).
- **`dtos/`**: Dữ liệu gửi đi/nhận về từ Client (Request/Response). Tránh lộ thông tin nhạy cảm của DB.
- **`repositories/`**: Tầng truy vấn DB trực tiếp (SQL queries).
- **`services/`**: Tầng xử lý nghiệp vụ chính (Business Logic). Kết nối Repositories, Utils, Mail...
- **`handlers/`**: Tiếp nhận HTTP Request, validate dữ liệu và gọi Service.
- **`routes/`**: Định nghĩa các endpoints của API.

## 2. Tầm Quan Trọng Của `lib.rs`
- **Tách biệt (Decoupling)**: Giúp mã nguồn có tính module hóa cao.
- **Integration Testing**: Cho phép các script kiểm thử trong thư mục `tests/` có thể gọi vào logic của ứng dụng.
- **Build Speed**: Tối ưu hóa quá trình biên dịch của Rust.

## 3. Quản Lý Địa Chỉ Network (`std` vs `tokio`)
- **`std::net::SocketAddr`**: Nên dùng để định nghĩa địa chỉ IP/Port vì nó là cấu trúc dữ liệu tĩnh, nhẹ và là chuẩn chung của mọi thư viện Network trong Rust.
- **`tokio::net`**: Chỉ dùng khi thực hiện các hành động I/O bất đồng bộ thực sự (`bind`, `connect`, `accept`).
- **Lý do**: Tách biệt giữa "Thông tin địa chỉ" (Data) và "Hành động kết nối" (Async I/O).

## 4. Quy Trình Phát Triển Tính Năng (Workflow)
1. Định nghĩa **DTO** (Dữ liệu vào/ra).
2. Viết **Repository** (Truy vấn dữ liệu).
3. Viết **Service** (Xử lý logic nghiệp vụ).
4. Viết **Handler** (Nhận API call).
5. Đăng ký **Route**.

---
*Cập nhật: 2026-03-01*
