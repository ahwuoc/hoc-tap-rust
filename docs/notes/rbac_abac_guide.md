# Hướng dẫn về RBAC và ABAC trong Rust Backend

Dự án `permission_deep` được thiết kế để áp dụng hai mô hình kiểm soát truy cập phổ biến nhất hiện nay: RBAC và ABAC.

## 1. RBAC (Role-Based Access Control) - Kiểm soát dựa trên Vai trò

### Khái niệm:
Truy cập được cấp dựa trên **Vai trò (Role)** của người dùng.
- **Mối quan hệ**: User -> Roles -> Permissions.
- **Ví dụ**: User "A" có vai trò là "Admin" -> "Admin" có quyền "delete_user".

### Cách triển khai trong dự án:
1. **Database Schema**:
    - `users`: lưu thông tin người dùng.
    - `roles`: lưu tên vai trò (Admin, Editor, User).
    - `permissions`: lưu các hành động cụ thể (user:create, post:edit).
    - `role_permissions`: bảng trung gian nối Role và Permission.
2. **Middleware**: Kiểm tra xem User hiện tại có Role/Permission cần thiết trước khi cho phép vào Handler.

---

## 2. ABAC (Attribute-Based Access Control) - Kiểm soát dựa trên Thuộc tính

### Khái niệm:
Truy cập được cấp dựa trên sự kết hợp của các **Thuộc tính (Attributes)**. Đây là mô hình linh hoạt và chi tiết hơn RBAC.
- **Thuộc tính bao gồm**:
    - **Subject**: Ai đang yêu cầu? (Phòng ban, cấp bậc, thời gian làm việc).
    - **Resource**: Tài nguyên là gì? (Loại file, độ mật, người sở hữu).
    - **Action**: Đang làm gì? (Đọc, ghi, duyệt).
    - **Environment**: Bối cảnh? (Địa chỉ IP, thời gian trong ngày, vị trí địa lý).

### Ví dụ ABAC:
*"Cho phép nhân viên thuộc phòng **Kế toán** được **Chỉnh sửa** các **Hóa đơn** nếu hóa đơn đó thuộc **Chi nhánh Hà Nội** và thời gian hiện tại là **giờ hành chính**."*

### Cách triển khai trong dự án:
- Không chỉ dựa vào bảng DB, ABAC thường thực hiện logic kiểm tra trong **Service Layer**.
- Có thể sử dụng các engine luật (Policy Engine) hoặc viết logic bằng code Rust linh hoạt.

---

## 3. So Sánh & Sự Kết Hợp

| Đặc điểm | RBAC | ABAC |
|----------|------|------|
| **Độ chi tiết** | Thấp (Thô) | Cao (Tinh vi) |
| **Độ phức tạp** | Dễ triển khai | Phức tạp hơn |
| **Khả năng mở rộng** | Khó khi có hàng nghìn vai trò | Dễ quản lý bằng các chính sách (policies) |

**Trong doanh nghiệp**: Thường dùng **RBAC cho các quyền cơ bản** và dùng **ABAC cho các điều kiện đặc biệt** (Ví dụ: Admin nhưng chỉ được sửa bài viết của chính mình tạo ra).

---

## Lộ trình học tập trong dự án này:
1. **Giai đoạn 1**: Thiết kế DB cho RBAC cơ bản (User, Role, Permission).
2. **Giai đoạn 2**: Viết Middleware kiểm tra JWT và Role.
3. **Giai đoạn 3**: Nâng cấp lên ABAC bằng cách thêm các điều kiện logic (ví dụ: `is_owner`).
4. **Giai đoạn 4**: Tối ưu hóa hiệu năng bằng cách Cache quyền hạn vào Redis.
