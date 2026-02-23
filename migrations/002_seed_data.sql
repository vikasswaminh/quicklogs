-- Seed data for development/testing
-- Run manually after initial migration if needed

-- Default admin user (password: admin123)
INSERT INTO users (email, password_hash, role, created_at, updated_at)
VALUES (
    'admin@example.com',
    '$argon2id$v=19$m=19456,t=2,p=1$VE0xTjZVSzNSMDlXZ01XTA$Kt+1KMK6L4QgG/MKqh3AFhBtLbBK12QyOl5xNlBP+Mk',
    'admin',
    NOW(),
    NOW()
)
ON CONFLICT (email) DO NOTHING;
