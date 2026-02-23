-- Migration: SSO/OIDC, Alerting, Audit Logging, Data Retention

-- ============================================
-- SSO/OIDC Configuration
-- ============================================

-- SSO Providers table (OIDC/OAuth2)
CREATE TABLE sso_providers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL UNIQUE,
    provider_type VARCHAR(20) NOT NULL CHECK (provider_type IN ('oidc', 'saml', 'oauth2')),
    client_id VARCHAR(500) NOT NULL,
    client_secret VARCHAR(1000) NOT NULL,
    issuer_url VARCHAR(500),
    authorization_endpoint VARCHAR(500),
    token_endpoint VARCHAR(500),
    userinfo_endpoint VARCHAR(500),
    jwks_uri VARCHAR(500),
    scopes TEXT[] NOT NULL DEFAULT '{openid,email,profile}',
    attribute_mappings JSONB NOT NULL DEFAULT '{}',
    is_active BOOLEAN NOT NULL DEFAULT true,
    is_default BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- User SSO linkages
CREATE TABLE user_sso_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider_id UUID NOT NULL REFERENCES sso_providers(id) ON DELETE CASCADE,
    external_user_id VARCHAR(255) NOT NULL,
    external_email VARCHAR(255) NOT NULL,
    raw_attributes JSONB NOT NULL DEFAULT '{}',
    last_login_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(provider_id, external_user_id)
);

-- Add MFA support to users
ALTER TABLE users ADD COLUMN IF NOT EXISTS mfa_enabled BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE users ADD COLUMN IF NOT EXISTS mfa_secret VARCHAR(500);
ALTER TABLE users ADD COLUMN IF NOT EXISTS mfa_backup_codes TEXT[] DEFAULT '{}';
ALTER TABLE users ADD COLUMN IF NOT EXISTS auth_method VARCHAR(20) NOT NULL DEFAULT 'local' CHECK (auth_method IN ('local', 'sso', 'api_key'));
ALTER TABLE users ADD COLUMN IF NOT EXISTS sso_provider_id UUID REFERENCES sso_providers(id);

-- API Keys table
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    key_hash VARCHAR(255) NOT NULL UNIQUE,
    key_prefix VARCHAR(20) NOT NULL,
    scopes TEXT[] NOT NULL DEFAULT '{read}',
    expires_at TIMESTAMPTZ,
    last_used_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID REFERENCES users(id)
);

-- ============================================
-- RBAC - Role-Based Access Control
-- ============================================

-- Permissions catalog
CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    resource VARCHAR(50) NOT NULL,
    action VARCHAR(50) NOT NULL,
    description TEXT,
    UNIQUE(resource, action)
);

-- Roles table (extended from enum)
CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(50) NOT NULL UNIQUE,
    description TEXT,
    is_system BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Role-Permission mappings
CREATE TABLE role_permissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    UNIQUE(role_id, permission_id)
);

-- User-Role assignments
CREATE TABLE user_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_by UUID REFERENCES users(id),
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    UNIQUE(user_id, role_id)
);

-- ============================================
-- Alerting System
-- ============================================

-- Alert rules
CREATE TABLE alert_rules (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(200) NOT NULL,
    description TEXT,
    is_active BOOLEAN NOT NULL DEFAULT true,
    
    -- Condition configuration
    condition_type VARCHAR(50) NOT NULL CHECK (condition_type IN (
        'risk_score_threshold', 'incident_created', 'agent_offline',
        'anomaly_detected', 'custom_query', 'baseline_deviation'
    )),
    condition_config JSONB NOT NULL DEFAULT '{}',
    
    -- Threshold settings
    severity_threshold VARCHAR(20) CHECK (severity_threshold IN ('low', 'medium', 'high', 'critical')),
    risk_score_min INTEGER CHECK (risk_score_min >= 0 AND risk_score_min <= 100),
    
    -- Rate limiting
    cooldown_minutes INTEGER NOT NULL DEFAULT 60,
    max_alerts_per_hour INTEGER NOT NULL DEFAULT 10,
    
    -- Time-based rules
    schedule_enabled BOOLEAN NOT NULL DEFAULT false,
    schedule_config JSONB DEFAULT '{}',
    
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Alert notification channels
CREATE TABLE alert_channels (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(200) NOT NULL,
    channel_type VARCHAR(50) NOT NULL CHECK (channel_type IN (
        'email', 'slack', 'webhook', 'pagerduty', 'teams', 'discord'
    )),
    config JSONB NOT NULL DEFAULT '{}',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Alert rule to channel mappings
CREATE TABLE alert_rule_channels (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    alert_rule_id UUID NOT NULL REFERENCES alert_rules(id) ON DELETE CASCADE,
    alert_channel_id UUID NOT NULL REFERENCES alert_channels(id) ON DELETE CASCADE,
    priority INTEGER NOT NULL DEFAULT 1,
    UNIQUE(alert_rule_id, alert_channel_id)
);

-- Alert history
CREATE TABLE alerts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    alert_rule_id UUID NOT NULL REFERENCES alert_rules(id),
    incident_id UUID REFERENCES incidents(id),
    status VARCHAR(20) NOT NULL DEFAULT 'fired' CHECK (status IN ('fired', 'acknowledged', 'resolved', 'suppressed')),
    severity VARCHAR(20) NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    context_data JSONB NOT NULL DEFAULT '{}',
    acknowledged_by UUID REFERENCES users(id),
    acknowledged_at TIMESTAMPTZ,
    resolved_by UUID REFERENCES users(id),
    resolved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Alert notifications sent
CREATE TABLE alert_notifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    alert_id UUID NOT NULL REFERENCES alerts(id),
    channel_id UUID NOT NULL REFERENCES alert_channels(id),
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'sent', 'failed', 'retrying')),
    recipient TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}',
    error_message TEXT,
    sent_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================
-- Audit Logging
-- ============================================

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    -- Actor information
    user_id UUID REFERENCES users(id),
    user_email VARCHAR(255),
    api_key_id UUID REFERENCES api_keys(id),
    session_id VARCHAR(255),
    ip_address INET,
    user_agent TEXT,
    
    -- Action details
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(50) NOT NULL,
    resource_id VARCHAR(255),
    
    -- Request/Response
    request_method VARCHAR(10),
    request_path TEXT,
    request_body JSONB,
    response_status INTEGER,
    
    -- Changes
    old_values JSONB,
    new_values JSONB,
    
    -- Metadata
    metadata JSONB NOT NULL DEFAULT '{}',
    
    -- Integrity
    integrity_hash VARCHAR(255)
);

-- ============================================
-- Data Retention Policies
-- ============================================

CREATE TABLE retention_policies (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(200) NOT NULL,
    description TEXT,
    
    -- Target data
    target_table VARCHAR(100) NOT NULL,
    target_filter JSONB DEFAULT '{}',
    
    -- Retention settings
    retention_days INTEGER NOT NULL,
    archive_enabled BOOLEAN NOT NULL DEFAULT false,
    archive_location VARCHAR(500),
    
    -- Action
    action VARCHAR(20) NOT NULL DEFAULT 'delete' CHECK (action IN ('delete', 'archive', 'anonymize')),
    
    -- Scheduling
    is_active BOOLEAN NOT NULL DEFAULT true,
    last_run_at TIMESTAMPTZ,
    next_run_at TIMESTAMPTZ,
    
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Archived data tracking
CREATE TABLE archived_data (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    original_table VARCHAR(100) NOT NULL,
    original_id UUID NOT NULL,
    archive_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    retention_days INTEGER NOT NULL,
    deletion_date TIMESTAMPTZ NOT NULL,
    archive_location VARCHAR(500),
    metadata JSONB NOT NULL DEFAULT '{}'
);

-- ============================================
-- Indexes
-- ============================================

CREATE INDEX idx_user_sso_links_user ON user_sso_links(user_id);
CREATE INDEX idx_user_sso_links_provider ON user_sso_links(provider_id);
CREATE INDEX idx_api_keys_user ON api_keys(user_id);
CREATE INDEX idx_api_keys_hash ON api_keys(key_hash);

CREATE INDEX idx_user_roles_user ON user_roles(user_id);
CREATE INDEX idx_user_roles_role ON user_roles(role_id);

CREATE INDEX idx_alert_rules_active ON alert_rules(is_active);
CREATE INDEX idx_alert_rules_created_by ON alert_rules(created_by);

CREATE INDEX idx_alerts_rule ON alerts(alert_rule_id);
CREATE INDEX idx_alerts_status ON alerts(status);
CREATE INDEX idx_alerts_created ON alerts(created_at);
CREATE INDEX idx_alerts_incident ON alerts(incident_id);

CREATE INDEX idx_audit_logs_timestamp ON audit_logs(timestamp);
CREATE INDEX idx_audit_logs_user ON audit_logs(user_id);
CREATE INDEX idx_audit_logs_action ON audit_logs(action);
CREATE INDEX idx_audit_logs_resource ON audit_logs(resource_type, resource_id);

CREATE INDEX idx_retention_policies_active ON retention_policies(is_active);

-- ============================================
-- Seed Data
-- ============================================

-- Insert default roles
INSERT INTO roles (name, description, is_system) VALUES
    ('admin', 'Full system access', true),
    ('analyst', 'View and analyze data, manage incidents', true),
    ('viewer', 'Read-only access', true),
    ('security_engineer', 'Manage alerts and correlation rules', true)
ON CONFLICT (name) DO NOTHING;

-- Insert default permissions
INSERT INTO permissions (resource, action, description) VALUES
    ('users', 'read', 'View user information'),
    ('users', 'create', 'Create new users'),
    ('users', 'update', 'Update user details'),
    ('users', 'delete', 'Delete users'),
    ('incidents', 'read', 'View incidents'),
    ('incidents', 'create', 'Create incidents'),
    ('incidents', 'update', 'Update incident status'),
    ('incidents', 'delete', 'Delete incidents'),
    ('summaries', 'read', 'View telemetry summaries'),
    ('alerts', 'read', 'View alert rules and history'),
    ('alerts', 'create', 'Create alert rules'),
    ('alerts', 'update', 'Modify alert rules'),
    ('alerts', 'delete', 'Delete alert rules'),
    ('settings', 'read', 'View system settings'),
    ('settings', 'update', 'Modify system settings'),
    ('audit_logs', 'read', 'View audit logs')
ON CONFLICT (resource, action) DO NOTHING;

-- Assign permissions to roles
-- Admin gets all permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r, permissions p WHERE r.name = 'admin'
ON CONFLICT DO NOTHING;

-- Analyst permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id 
FROM roles r, permissions p 
WHERE r.name = 'analyst' 
AND p.resource IN ('incidents', 'summaries', 'alerts')
ON CONFLICT DO NOTHING;

-- Viewer permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id 
FROM roles r, permissions p 
WHERE r.name = 'viewer' 
AND p.action = 'read'
ON CONFLICT DO NOTHING;

-- Assign admin role to existing admin user
INSERT INTO user_roles (user_id, role_id)
SELECT u.id, r.id 
FROM users u, roles r 
WHERE u.email = 'admin@example.com' AND r.name = 'admin'
ON CONFLICT DO NOTHING;

-- ============================================
-- Triggers
-- ============================================

CREATE TRIGGER update_sso_providers_updated_at BEFORE UPDATE ON sso_providers
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_alert_rules_updated_at BEFORE UPDATE ON alert_rules
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_alert_channels_updated_at BEFORE UPDATE ON alert_channels
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_retention_policies_updated_at BEFORE UPDATE ON retention_policies
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
