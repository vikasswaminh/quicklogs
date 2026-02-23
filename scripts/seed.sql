-- Seed data for EdgeAI Telemetry MVP

-- Create default admin user (password: admin123)
INSERT INTO users (id, email, password_hash, role, created_at, updated_at)
VALUES (
    gen_random_uuid(),
    'admin@example.com',
    '$argon2id$v=19$m=19456,t=2,p=1$VE0xTjZVSzNSMDlXZ01XTA$Kt+1KMK6L4QgG/MKqh3AFhBtLbBK12QyOl5xNlBP+Mk', -- admin123
    'admin',
    NOW(),
    NOW()
)
ON CONFLICT (email) DO NOTHING;

-- Create some test identity nodes
INSERT INTO nodes (id, node_type, label, metadata, risk_score, created_at, updated_at)
VALUES 
    (gen_random_uuid(), 'identity', 'admin@example.com', '{"type": "user", "department": "IT"}', 15.0, NOW(), NOW()),
    (gen_random_uuid(), 'identity', 'user1@example.com', '{"type": "user", "department": "Sales"}', 5.0, NOW(), NOW()),
    (gen_random_uuid(), 'identity', 'user2@example.com', '{"type": "user", "department": "Engineering"}', 8.0, NOW(), NOW()),
    (gen_random_uuid(), 'resource', 'file-server-01', '{"type": "server", "os": "linux"}', 0.0, NOW(), NOW()),
    (gen_random_uuid(), 'resource', 'database-prod', '{"type": "database", "engine": "postgres"}', 0.0, NOW(), NOW()),
    (gen_random_uuid(), 'service', 'auth-service', '{"type": "microservice"}', 0.0, NOW(), NOW()),
    (gen_random_uuid(), 'network', 'vlan-100', '{"type": "vlan", "cidr": "10.0.1.0/24"}', 0.0, NOW(), NOW())
ON CONFLICT (label) DO NOTHING;

-- Create some test edges
WITH 
    admin AS (SELECT id FROM nodes WHERE label = 'admin@example.com'),
    fs AS (SELECT id FROM nodes WHERE label = 'file-server-01'),
    db AS (SELECT id FROM nodes WHERE label = 'database-prod'),
    auth AS (SELECT id FROM nodes WHERE label = 'auth-service')
INSERT INTO edges (id, source_id, target_id, relationship, metadata, first_seen, last_seen, event_count)
SELECT 
    gen_random_uuid(),
    admin.id,
    fs.id,
    'accessed'::relationship_type,
    '{}',
    NOW() - INTERVAL '7 days',
    NOW(),
    150
FROM admin, fs
UNION ALL
SELECT 
    gen_random_uuid(),
    admin.id,
    db.id,
    'accessed'::relationship_type,
    '{}',
    NOW() - INTERVAL '7 days',
    NOW(),
    500
FROM admin, db
UNION ALL
SELECT 
    gen_random_uuid(),
    auth.id,
    db.id,
    'authenticated'::relationship_type,
    '{}',
    NOW() - INTERVAL '7 days',
    NOW(),
    10000
FROM auth, db;

-- Create some test events for the past hour
INSERT INTO raw_events (id, timestamp, source, identity, event_type, severity, metadata, created_at)
SELECT 
    gen_random_uuid(),
    NOW() - (random() * INTERVAL '1 hour'),
    CASE random()::int % 4 
        WHEN 0 THEN 'auth-service'
        WHEN 1 THEN 'file-server'
        WHEN 2 THEN 'database'
        ELSE 'api-gateway'
    END,
    CASE random()::int % 4
        WHEN 0 THEN 'admin@example.com'
        WHEN 1 THEN 'user1@example.com'
        WHEN 2 THEN 'user2@example.com'
        ELSE 'service-account'
    END,
    CASE random()::int % 5
        WHEN 0 THEN 'auth_success'
        WHEN 1 THEN 'auth_failure'
        WHEN 2 THEN 'file_access'
        WHEN 3 THEN 'db_query'
        ELSE 'api_request'
    END,
    CASE random()::int % 5
        WHEN 0 THEN 'critical'
        WHEN 1 THEN 'high'
        WHEN 2 THEN 'medium'
        WHEN 3 THEN 'low'
        ELSE 'info'
    END,
    jsonb_build_object('ip', '192.168.1.' || (random() * 255)::int),
    NOW()
FROM generate_series(1, 1000);
