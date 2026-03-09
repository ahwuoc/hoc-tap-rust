
CREATE TABLE roles (
    id CHAR(36) PRIMARY KEY,
    name VARCHAR(50) NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
-- 2. Bảng lưu trữ quyền cụ thể (Permissions)
CREATE TABLE permissions (
    id CHAR(36) PRIMARY KEY,
    code VARCHAR(100) NOT NULL UNIQUE, -- Ví dụ: 'user.create', 'post.delete'
    description TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 3. Bảng lưu trữ người dùng (Users)
CREATE TABLE users (
    id CHAR(36) PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

-- 4. Bảng trung gian User - Role (Một user có thể có nhiều Role)
CREATE TABLE user_roles (
    user_id CHAR(36),
    role_id CHAR(36),
    PRIMARY KEY (user_id, role_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (role_id) REFERENCES roles(id) ON DELETE CASCADE
);

-- 5. Bảng trung gian Role - Permission (Một Role có nhiều quyền)
CREATE TABLE role_permissions (
    role_id CHAR(36),
    permission_id CHAR(36),
    PRIMARY KEY (role_id, permission_id),
    FOREIGN KEY (role_id) REFERENCES roles(id) ON DELETE CASCADE,
    FOREIGN KEY (permission_id) REFERENCES permissions(id) ON DELETE CASCADE
);

-- Chèn dữ liệu mẫu để test
-- Lưu ý: ID thực tế nên generate bằng logic code (Vd: uuid crate)
INSERT INTO roles (id, name, description) VALUES 
('r1', 'SUPER_ADMIN', 'Toàn quyền hệ thống'),
('r2', 'MEMBER', 'Người dùng thông thường');

INSERT INTO permissions (id, code, description) VALUES 
('p1', 'user.create', 'Quyền tạo người dùng'),
('p2', 'user.view', 'Quyền xem danh sách người dùng'),
('p3', 'user.delete', 'Quyền xóa người dùng');

-- Gán quyền cho Role SUPER_ADMIN
INSERT INTO role_permissions (role_id, permission_id) VALUES 
('r1', 'p1'), ('r1', 'p2'), ('r1', 'p3'),
('r2', 'p2'); -- MEMBER chỉ được xem
