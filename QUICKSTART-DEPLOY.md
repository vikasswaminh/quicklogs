# Quick Deploy Guide - EdgeAI Telemetry to Production

Get your EdgeAI Telemetry SIEM running on DigitalOcean in under 20 minutes.

## Prerequisites (Install These First)

```powershell
# 1. GitHub CLI
winget install --id GitHub.cli
gh auth login

# 2. DigitalOcean CLI
winget install DigitalOcean.doctl
doctl auth init

# 3. SSH (included in Windows 10/11)
ssh -V
```

## Option 1: One-Command Deploy (Recommended)

```powershell
# Open PowerShell as Administrator
cd "C:\Users\test\Desktop\siem ai\scripts"

# Run complete deployment
.\deploy-all.ps1
```

This will:
1. ✅ Create GitHub repository named "quicklogs"
2. ✅ Create DigitalOcean VM (2 vCPU, 4GB RAM)
3. ✅ Deploy the application
4. ✅ Configure firewall & security
5. ✅ Run health checks

**Estimated time: 15-20 minutes**

## Option 2: Step-by-Step Deploy

If you prefer to run each step manually:

### Step 1: Create GitHub Repository (2 min)

```powershell
cd "C:\Users\test\Desktop\siem ai\scripts"
.\01-create-github-repo.ps1 -RepoName "quicklogs"
```

**What this does:**
- Creates GitHub repo: `https://github.com/YOUR_USERNAME/quicklogs`
- Pushes your local code
- Sets up topics, wiki, discussions
- Creates v0.2.0 release

### Step 2: Create DigitalOcean VM (5 min)

```powershell
.\02-create-do-vm.ps1 -DropletName "quicklogs-prod"
```

**What this creates:**
- Ubuntu 22.04 LTS server
- 2 vCPUs, 4GB RAM, 80GB SSD
- Docker & Docker Compose pre-installed
- Firewall configured (ports 22, 80, 443, 8080, 50051)
- SSH key authentication
- fail2ban for security

**Cost:** ~$24/month + $4.80 for backups (optional)

### Step 3: Deploy Application (8 min)

```powershell
.\03-deploy-to-production.ps1 `
    -DropletIp "YOUR_DROPLET_IP" `
    -GitHubRepo "YOUR_USERNAME/quicklogs"
```

**What this deploys:**
- PostgreSQL database
- Cloud server (REST API + gRPC)
- Edge agent
- Nginx reverse proxy
- Frontend dashboard

## After Deployment

### 1. Access Your SIEM

```
Dashboard: http://YOUR_DROPLET_IP
API: http://YOUR_DROPLET_IP:8080
Health: http://YOUR_DROPLET_IP:8080/health
```

### 2. Login Credentials

```
Email: admin@example.com
Password: admin123
⚠️  CHANGE THIS IMMEDIATELY!
```

### 3. SSH to Server

```powershell
ssh edgeai@YOUR_DROPLET_IP

# View logs
cd /opt/edgeai && docker-compose logs -f

# Restart services
docker-compose restart

# Update application
git pull && docker-compose up -d --build
```

## Customization Options

### Use a Different Region

```powershell
.\02-create-do-vm.ps1 -Region "sgp1"  # Singapore
```

Available regions:
- `nyc1`, `nyc3` - New York
- `sfo3` - San Francisco  
- `ams3` - Amsterdam
- `sgp1` - Singapore
- `blr1` - Bangalore
- `lon1` - London

### Use a Smaller/Larger Server

```powershell
# Small (1 vCPU, 2GB) - $12/month
.\02-create-do-vm.ps1 -Size "s-1vcpu-2gb"

# Medium (2 vCPU, 4GB) - $24/month ⭐ Recommended
.\02-create-do-vm.ps1 -Size "s-2vcpu-4gb"

# Large (4 vCPU, 8GB) - $48/month
.\02-create-do-vm.ps1 -Size "s-4vcpu-8gb"
```

### Enable Backups & Monitoring

```powershell
.\02-create-do-vm.ps1 `
    -EnableBackups `
    -EnableMonitoring
```

### Use Custom Domain

```powershell
.\03-deploy-to-production.ps1 `
    -DropletIp "143.198.123.45" `
    -Domain "siem.yourcompany.com"
```

Then point your domain's A record to the droplet IP.

## Troubleshooting

### "Cannot connect to GitHub"

```powershell
gh auth login
# Follow prompts to authenticate
```

### "Cannot connect to DigitalOcean"

```powershell
doctl auth init
# Enter your DigitalOcean API token
```

### "SSH connection refused"

Wait 2-3 minutes after VM creation for cloud-init to complete, then retry.

### "Deployment failed"

Check logs:
```powershell
ssh edgeai@YOUR_DROPLET_IP
cd /opt/edgeai
docker-compose logs
```

## What's Deployed?

```
┌─────────────────────────────────────────────────────────┐
│              DigitalOcean Droplet                        │
│              Ubuntu 22.04 LTS                            │
│                                                         │
│  ┌─────────────┐  ┌─────────────┐  ┌──────────────┐    │
│  │    Nginx    │  │   Cloud     │  │    Edge      │    │
│  │   Port 80   │  │   Server    │  │    Agent     │    │
│  │  (Frontend) │  │  Port 8080  │  │  (Optional)  │    │
│  └──────┬──────┘  └──────┬──────┘  └──────────────┘    │
│         │                │                              │
│         └────────────────┼────────────────┐             │
│                          │                │             │
│                   ┌──────▼──────┐  ┌──────▼──────┐     │
│                   │ PostgreSQL  │  │   Health    │     │
│                   │  Port 5432  │  │    Check    │     │
│                   └─────────────┘  └─────────────┘     │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

## Security Features Enabled

- ✅ Firewall (UFW) - Only necessary ports open
- ✅ fail2ban - Blocks brute force attempts
- ✅ SSH key authentication - No password login
- ✅ Automatic security updates
- ✅ Non-root user for deployment
- ✅ Docker containers isolated

## Next Steps

1. **Configure SSO** (Optional)
   - See [SSO_OIDC_SETUP.md](SSO_OIDC_SETUP.md)
   - Supports Azure AD, Okta, Google

2. **Setup Alert Channels**
   - Slack webhooks
   - Email (SMTP)
   - PagerDuty

3. **Add Edge Agents**
   - Deploy agents to your servers
   - Configure to send to your droplet IP

4. **Configure Domain & SSL**
   - Point domain to droplet
   - Enable HTTPS with Let's Encrypt

## Support

- Documentation: [scripts/README.md](scripts/README.md)
- API Docs: [API.md](API.md)
- Troubleshooting: Check `docker-compose logs`

---

**Ready to deploy?**

```powershell
cd "C:\Users\test\Desktop\siem ai\scripts"
.\deploy-all.ps1
```
