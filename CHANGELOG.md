# Changelog

All notable changes to EdgeAI Telemetry will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- Data retention policy enforcement
- Threat intelligence integration (MISP, Abuse.ch)
- Scheduled PDF reports
- Multi-source log ingestion (Syslog, Filebeat)
- Full-text search and query language

---

## [0.2.0] - 2026-02-23

### Added - Enterprise Security Features

#### SSO/OIDC Authentication
- OpenID Connect (OIDC) support for enterprise identity providers
- Support for Azure AD, Okta, Google Workspace, Auth0, Keycloak
- Automatic user provisioning (Just-in-Time)
- State/nonce validation for CSRF protection
- JWT token-based session management
- New API endpoints:
  - `GET /api/v1/auth/sso/providers` - List configured providers
  - `POST /api/v1/auth/sso/login/:provider_id` - Initiate SSO login
  - `POST /api/v1/auth/sso/callback/:provider_id` - SSO callback handler
- Database schema: `sso_providers`, `user_sso_links` tables

#### MFA/TOTP Support
- Time-based One-Time Password (TOTP) implementation
- Support for Google Authenticator, Authy, Microsoft Authenticator
- QR code generation for easy setup
- Backup codes for account recovery
- MFA enable/disable flows
- New API endpoints:
  - `POST /api/v1/auth/mfa/setup` - Generate MFA secret and QR code
  - `POST /api/v1/auth/mfa/enable` - Enable MFA with verification
  - `POST /api/v1/auth/mfa/disable` - Disable MFA
  - `POST /api/v1/auth/mfa/verify` - Verify TOTP code

#### Role-Based Access Control (RBAC)
- Granular permission system with resource:action format
- Built-in roles: Admin, Analyst, Viewer, Security Engineer
- Custom role creation and management
- Permission-to-role assignments
- User-to-role assignments with optional expiration
- Database schema: `roles`, `permissions`, `role_permissions`, `user_roles` tables
- New API endpoints:
  - `GET /api/v1/roles` - List roles
  - `POST /api/v1/roles` - Create role
  - `GET /api/v1/roles/:id/permissions` - Get role permissions
  - `POST /api/v1/roles/:id/permissions` - Assign permission
  - `GET /api/v1/permissions` - List all permissions

#### User Management
- Full user CRUD operations
- Role assignment and revocation
- API key management per user
- User activity tracking (last login, auth method)
- Admin-only user management interface
- New API endpoints:
  - `GET /api/v1/users` - List all users
  - `POST /api/v1/users` - Create user
  - `GET /api/v1/users/:id` - Get user details
  - `DELETE /api/v1/users/:id` - Delete user
  - `POST /api/v1/users/:id/roles` - Assign role to user
  - `DELETE /api/v1/users/:id/roles/:role_id` - Remove role from user

#### Alerting & Notifications
- Multi-channel alert support (Email, Slack, Webhook, PagerDuty, Teams)
- Alert rules with multiple condition types:
  - Risk score threshold
  - Incident created
  - Agent offline
  - Anomaly detected
  - Custom query conditions
- Rate limiting (cooldown periods, max alerts per hour)
- Schedule-based rules (time windows)
- Alert acknowledgment and resolution workflow
- Alert history and audit trail
- Database schema: `alert_rules`, `alert_channels`, `alert_rule_channels`, `alerts`, `alert_notifications` tables
- New API endpoints:
  - `GET /api/v1/alerting/rules` - List alert rules
  - `POST /api/v1/alerting/rules` - Create alert rule
  - `POST /api/v1/alerting/rules/:id/toggle` - Enable/disable rule
  - `GET /api/v1/alerting/channels` - List notification channels
  - `POST /api/v1/alerting/channels` - Create channel
  - `POST /api/v1/alerting/channels/:id/test` - Test channel
  - `GET /api/v1/alerting/alerts` - List alerts
  - `POST /api/v1/alerting/alerts/:id/acknowledge` - Acknowledge alert
  - `POST /api/v1/alerting/alerts/:id/resolve` - Resolve alert

#### Audit Logging
- Complete activity trail for compliance
- Integrity hashing for tamper detection
- Detailed request/response logging
- IP address and user agent tracking
- Export capabilities (JSON, CSV)
- Statistics and analytics dashboard
- Database schema: `audit_logs` table with integrity verification
- New API endpoints:
  - `GET /api/v1/audit/logs` - Query audit logs with filters
  - `GET /api/v1/audit/stats` - Get audit statistics
  - `GET /api/v1/audit/export` - Export logs (JSON/CSV)

### Added - Frontend Pages

#### User Management (`/users`)
- User list with role display
- Create user modal with role selection
- Delete user functionality
- MFA status indicators
- SSO user identification
- KPI cards: Total Users, Active Users, MFA Enabled, SSO Users

#### Alert Configuration (`/alerts`)
- Three-tab interface: Rules, Channels, History
- Alert rules table with toggle switches
- Risk score threshold configuration
- Channel management (Email, Slack, Webhook)
- Alert testing functionality
- Alert history with acknowledge/resolve actions
- KPI cards: Total Rules, Active Rules, Notification Channels, Fired Alerts

#### Audit Logs (`/audit`)
- Filterable audit log table
- Action and resource type filtering
- Export to JSON/CSV
- Statistics dashboard (top actions, resources)
- Integrity verification indicators

#### Vendor Comparison (`/compare`)
- Feature comparison with top 4 SIEM vendors
- Interactive ROI calculator
- Cost savings visualization
- Feature matrix with 10+ capabilities
- Quick win recommendations

#### User Guide (`/docs`)
- Comprehensive documentation interface
- Getting started guide
- Deployment instructions
- Configuration reference
- API documentation
- Incident response guide

### Added - Documentation
- `SSO_OIDC_SETUP.md` - Complete SSO configuration guide
- Updated `README.md` with enterprise features
- Updated `MISSING_FEATURES_SUGGESTIONS.md` with roadmap

### Changed
- **Navigation**: Added Alerts, Users (admin), Audit Logs (admin) to sidebar
- **Authentication**: Login now supports MFA flow
- **Authorization**: All API endpoints now enforce RBAC permissions
- **Dashboard**: Added links to new features

### Database Migrations
- **003_sso_alerting_audit.sql** - New tables for:
  - SSO/OIDC providers
  - User SSO links
  - API keys
  - Roles and permissions
  - Alert rules and channels
  - Audit logs
  - Retention policies
  - Archived data tracking

### Security
- JWT tokens with configurable expiration
- bcrypt password hashing
- HMAC-SHA1 for TOTP
- CSRF protection via state parameter in SSO
- Role-based access control on all endpoints
- Audit logging with integrity verification

### Dependencies Added
```toml
# Auth
openidconnect = "3.5"
oauth2 = "4.4"
reqwest = { version = "0.11", features = ["json"] }

# MFA
totp-rs = { version = "5.5", features = ["qr"] }
base32 = "0.5"
hmac = "0.12"
sha1 = "0.10"
sha2 = "0.10"
hex = "0.4"
rand = "0.8"

# Email
lettre = { version = "0.11", features = ["tokio1", "tokio1-native-tls"] }

# Utility
urlencoding = "2.1"
md5 = "0.7"
bcrypt = "0.15"
```

---

## [0.1.0] - 2026-02-20

### Added - Initial Release

#### Core Platform
- Edge-first telemetry architecture
- 60-second window aggregation at edge
- zstd compression (5:1 ratio)
- Local anomaly detection (Isolation Forest)
- SQLite offline buffer for resilience
- gRPC protocol for edge-to-cloud communication

#### Cloud Server
- Axum-based REST API
- Tonic gRPC service
- PostgreSQL storage
- AI correlation engine
- Graph analysis (identity relationships)

#### Frontend
- React + TypeScript dashboard
- Real-time metrics display
- Incident management
- Graph visualization
- Telemetry explorer

#### Deployment
- Docker Compose orchestration
- Single VM deployment option
- Health check endpoints

### Security
- Blake3 identity hashing
- mTLS for gRPC
- Encrypted SQLite buffer
- CORS configuration

---

## Version History

| Version | Date | Key Features |
|---------|------|--------------|
| 0.2.0 | 2026-02-23 | SSO/OIDC, MFA, RBAC, Alerting, Audit Logging |
| 0.1.0 | 2026-02-20 | Initial MVP - Edge aggregation, dashboard |

---

## Migration Guides

### Upgrading from 0.1.0 to 0.2.0

1. **Run database migrations:**
```bash
psql -U edgeai -d edgeai -f migrations/003_sso_alerting_audit.sql
```

2. **Update environment variables:**
```bash
# Add to .env
JWT_SECRET=your-256-bit-secret-here
ENABLE_SSO=false  # Set to true when ready
BASE_URL=https://your-server
```

3. **Rebuild and restart:**
```bash
docker-compose down
docker-compose build
docker-compose up -d
```

4. **Configure admin user:**
```bash
# Login with default credentials
# Navigate to /users and change default admin password
```

5. **(Optional) Configure SSO:**
See [SSO_OIDC_SETUP.md](SSO_OIDC_SETUP.md) for provider-specific instructions.

---

**Full Changelog:** [Compare versions](https://github.com/yourusername/edgeai-telemetry/compare)
