CREATE TABLE IF NOT EXISTS route_permissions (
    id VARCHAR(36) PRIMARY KEY,
    route_pattern VARCHAR(255) NOT NULL,
    method VARCHAR(10) NOT NULL DEFAULT '*',
    permission_code VARCHAR(100) NOT NULL,
    UNIQUE(route_pattern, method)
);

-- Seed: thêm các route cần phân quyền
INSERT INTO route_permissions (id, route_pattern, method, permission_code) VALUES
    (UUID(), '/users/*', 'GET', 'user.view'),
    (UUID(), '/users/*', 'PUT', 'user.edit'),
    (UUID(), '/users/*', 'DELETE', 'user.delete');
