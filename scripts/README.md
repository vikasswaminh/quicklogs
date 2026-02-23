# EdgeAI Telemetry - Deployment Scripts

Complete automation scripts for deploying EdgeAI Telemetry to production using GitHub and DigitalOcean.

## Prerequisites

### Required Tools

1. **GitHub CLI** (`gh`)
   ```powershell
   winget install --id GitHub.cli
   gh auth login
   ```

2. **DigitalOcean CLI** (`doctl`)
   ```powershell
   winget install DigitalOcean.doctl
   doctl auth init
   ```

3. **SSH Client** (Windows OpenSSH or Git Bash)
   ```powershell
   # Windows 10/11 includes OpenSSH by default
   # Verify: ssh -V
   ```

## Quick Start

### Option 1: Run All Scripts Sequentially

```powershell
cd "C:\Users\test\Desktop\siem ai\scripts"
.\deploy-all.ps1
```

### Option 2: Run Scripts Individually

```powershell
cd "C:\Users\test\Desktop\siem ai\scripts"

# Step 1: Create GitHub repository
.\01-create-github-repo.ps1 -RepoName "quicklogs" -Visibility "public"

# Step 2: Create DigitalOcean VM
.\02-create-do-vm.ps1 -DropletName "quicklogs-production"

# Step 3: Deploy to production
.\03-deploy-to-production.ps1 -DropletIp "YOUR_DROPLET_IP"
```

## Scripts Overview

### 01-create-github-repo.ps1

Creates a GitHub repository for the project.

**Parameters:**
- `RepoName` - Repository name (default: "quicklogs")
- `Description` - Repository description
- `Visibility` - "public" or "private"
- `AddCollaborators` - Switch to add collaborators
- `Collaborators` - Array of GitHub usernames

**Example:**
```powershell
.\01-create-github-repo.ps1 `
    -RepoName "quicklogs" `
    -Description "Edge-first SIEM platform" `
    -Visibility "public" `
    -AddCollaborators `
    -Collaborators @("teammate1", "teammate2")
```

**Output:**
- Creates GitHub repository
- Pushes local code to repo
- Adds topics and enables features
- Creates v0.2.0 release
- Saves `.github-repo-info.json`

### 02-create-do-vm.ps1

Creates a DigitalOcean droplet (VM) for production hosting.

**Parameters:**
- `DropletName` - VM name (default: "quicklogs-production")
- `Region` - Data center region (default: "nyc3")
- `Size` - Droplet size (default: "s-2vcpu-4gb")
- `Image` - OS image (default: "ubuntu-22-04-x64")
- `SSHKeyName` - Existing SSH key name (optional)
- `EnableMonitoring` - Enable DO monitoring
- `EnableBackups` - Enable automated backups
- `Tags` - Tags for the droplet

**Regions:**
- `nyc1`, `nyc3` - New York
- `sfo3` - San Francisco
- `ams3` - Amsterdam
- `sgp1` - Singapore
- `blr1` - Bangalore
- `lon1` - London

**Sizes:**
- `s-1vcpu-1gb` - 1 vCPU, 1GB RAM ($6/mo)
- `s-1vcpu-2gb` - 1 vCPU, 2GB RAM ($12/mo)
- `s-2vcpu-4gb` - 2 vCPU, 4GB RAM ($24/mo) ⭐ Recommended
- `s-4vcpu-8gb` - 4 vCPU, 8GB RAM ($48/mo)

**Example:**
```powershell
.\02-create-do-vm.ps1 `
    -DropletName "quicklogs-prod" `
    -Region "nyc3" `
    -Size "s-2vcpu-4gb" `
    -EnableMonitoring `
    -EnableBackups
```

**Output:**
- Creates Ubuntu 22.04 droplet
- Configures firewall (UFW)
- Installs Docker & Docker Compose
- Sets up PostgreSQL client
- Configures fail2ban
- Creates swap file
- Saves `.do-droplet-info.json`

### 03-deploy-to-production.ps1

Deploys the application to the DigitalOcean VM.

**Parameters:**
- `DropletIp` - Server IP address
- `GitHubRepo` - GitHub repo (format: username/repo)
- `Domain` - Domain name (optional)
- `EnableSSL` - Enable HTTPS with Let's Encrypt
- `DBPassword` - PostgreSQL password (auto-generated if not provided)
- `JWTSecret` - JWT signing secret (auto-generated if not provided)
- `SkipTests` - Skip pre-deployment tests

**Example:**
```powershell
.\03-deploy-to-production.ps1 `
    -DropletIp "143.198.123.45" `
    -GitHubRepo "yourusername/quicklogs" `
    -Domain "siem.yourcompany.com"
```

**Output:**
- Clones repository on server
- Creates production environment
- Runs database migrations
- Builds and starts Docker containers
- Verifies deployment health
- Saves `.deployment-info.json`

## Deployment Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                   DigitalOcean Droplet                       │
│  Ubuntu 22.04 LTS - Docker & Docker Compose                  │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │   Nginx      │  │ Cloud Server │  │  Edge Agent      │   │
│  │   Port 80    │  │  Port 8080   │  │  (Aggregator)    │   │
│  │   Static     │  │   REST API   │  │                  │   │
│  │   Frontend   │  │   gRPC 50051 │  │                  │   │
│  └──────┬───────┘  └──────┬───────┘  └──────────────────┘   │
│         │                  │                                  │
│         └──────────────────┬──────────────────┐               │
│                            │                  │               │
│                     ┌──────▼──────┐  ┌──────▼──────┐         │
│                     │  PostgreSQL │  │   Health    │         │
│                     │   Port 5432 │  │   Checks    │         │
│                     │   (Volume)  │  │             │         │
│                     └─────────────┘  └─────────────┘         │
│                                                              │
└─────────────────────────────────────────────────────────────┘
         │
         ▼
   [User Access]
   http://your-droplet-ip
```

## Post-Deployment Tasks

### 1. Initial Setup

```bash
# SSH to server
ssh edgeai@YOUR_DROPLET_IP

# View logs
cd /opt/edgeai
docker-compose logs -f

# Check health
curl http://localhost:8080/health
```

### 2. Change Default Password

1. Open dashboard: `http://YOUR_DROPLET_IP`
2. Login with: `admin@example.com` / `admin123`
3. Navigate to User Management
4. Change password immediately

### 3. Configure Domain (Optional)

```bash
# Point your domain to the droplet IP
# Then enable SSL:
cd /opt/edgeai

# Edit nginx config for your domain
sudo nano nginx.conf

# Get SSL certificate with Let's Encrypt
docker run -it --rm \
  -v "$(pwd)/certbot/conf:/etc/letsencrypt" \
  -v "$(pwd)/certbot/www:/var/www/certbot" \
  certbot/certbot certonly \
  --standalone \
  -d yourdomain.com
```

### 4. Configure SSO (Optional)

See [SSO_OIDC_SETUP.md](../SSO_OIDC_SETUP.md) for provider-specific instructions.

### 5. Setup Monitoring

```bash
# Install DO agent (already done if -EnableMonitoring was used)
curl -sSL https://repos.insights.digitalocean.com/install.sh | sudo bash

# View metrics in DigitalOcean dashboard
```

## Troubleshooting

### Connection Refused

```bash
# Check firewall
sudo ufw status

# Check Docker containers
docker-compose ps

# Check logs
docker-compose logs cloud-server
```

### Database Connection Failed

```bash
# Check PostgreSQL
docker-compose exec postgres pg_isready -U edgeai

# Run migrations manually
docker-compose exec postgres psql -U edgeai -d edgeai -f /docker-entrypoint-initdb.d/003_sso_alerting_audit.sql
```

### Out of Memory

```bash
# Check memory usage
free -h

# View container stats
docker stats --no-stream

# Increase swap
sudo fallocate -l 4G /swapfile2
sudo chmod 600 /swapfile2
sudo mkswap /swapfile2
sudo swapon /swapfile2
```

## Backup & Recovery

### Automated Backups

Enable DigitalOcean backups when creating the droplet:
```powershell
.\02-create-do-vm.ps1 -EnableBackups
```

### Manual Database Backup

```bash
# SSH to server
ssh edgeai@YOUR_DROPLET_IP

# Backup database
docker-compose exec postgres pg_dump -U edgeai edgeai > backup_$(date +%Y%m%d).sql

# Download backup
scp edgeai@YOUR_DROPLET_IP:~/backup_*.sql .
```

### Restore from Backup

```bash
# Copy backup to server
scp backup_20240115.sql edgeai@YOUR_DROPLET_IP:~/

# Restore
ssh edgeai@YOUR_DROPLET_IP "cd /opt/edgeai && docker-compose exec -T postgres psql -U edgeai -d edgeai < ~/backup_20240115.sql"
```

## Security Checklist

- [ ] Change default admin password
- [ ] Configure firewall rules
- [ ] Enable automatic security updates
- [ ] Setup SSL/TLS certificates
- [ ] Configure SSO (if using)
- [ ] Enable MFA for admin accounts
- [ ] Review and restrict API key permissions
- [ ] Enable audit logging
- [ ] Setup log rotation
- [ ] Configure backups

## Updating the Application

```bash
# SSH to server
ssh edgeai@YOUR_DROPLET_IP

cd /opt/edgeai

# Pull latest code
git pull origin main

# Rebuild and restart
docker-compose down
docker-compose up -d --build

# Run migrations
docker-compose exec postgres psql -U edgeai -d edgeai -f migrations/*.sql

# Verify
curl http://localhost:8080/health
```

## Support

For issues or questions:
1. Check logs: `docker-compose logs`
2. Review documentation in repository
3. Check GitHub issues: `https://github.com/YOUR_REPO/issues`

---

**Estimated Deployment Time:** 15-20 minutes

**Estimated Monthly Cost:**
- DigitalOcean Droplet (s-2vcpu-4gb): $24/mo
- Backups (20% of droplet cost): $4.80/mo
- **Total: ~$29/mo**
