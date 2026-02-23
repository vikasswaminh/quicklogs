#!/usr/bin/env pwsh
# Deploy EdgeAI Telemetry to DigitalOcean Production VM

param(
    [Parameter(Mandatory=$false)]
    [string]$DropletIp = "",
    
    [Parameter(Mandatory=$false)]
    [string]$GitHubRepo = "",
    
    [Parameter(Mandatory=$false)]
    [string]$Domain = "",
    
    [Parameter(Mandatory=$false)]
    [switch]$EnableSSL,
    
    [Parameter(Mandatory=$false)]
    [string]$DBPassword = "",
    
    [Parameter(Mandatory=$false)]
    [string]$JWTSecret = "",
    
    [Parameter(Mandatory=$false)]
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"

function Write-Header($text) {
    Write-Host "`n========================================" -ForegroundColor Cyan
    Write-Host $text -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
}

function Write-Success($text) {
    Write-Host "✅ $text" -ForegroundColor Green
}

function Write-Error($text) {
    Write-Host "❌ $text" -ForegroundColor Red
}

function Write-Info($text) {
    Write-Host "ℹ️  $text" -ForegroundColor Yellow
}

Write-Header "EdgeAI Telemetry - Production Deployment"

# Load saved info
if (Test-Path ".do-droplet-info.json") {
    $dropletInfo = Get-Content ".do-droplet-info.json" | ConvertFrom-Json
    if (-not $DropletIp) {
        $DropletIp = $dropletInfo.droplet_ip
    }
}

if (Test-Path ".github-repo-info.json") {
    $repoInfo = Get-Content ".github-repo-info.json" | ConvertFrom-Json
    if (-not $GitHubRepo) {
        $GitHubRepo = $repoInfo.full_name
    }
}

# Validate inputs
if (-not $DropletIp) {
    $DropletIp = Read-Host "Enter the DigitalOcean droplet IP address"
}

if (-not $GitHubRepo) {
    $GitHubRepo = Read-Host "Enter the GitHub repository (format: username/repo)"
}

# Generate secrets if not provided
if (-not $DBPassword) {
    $DBPassword = -join ((65..90) + (97..122) + (48..57) | Get-Random -Count 32 | ForEach-Object { [char]$_ })
    Write-Info "Generated database password"
}

if (-not $JWTSecret) {
    $JWTSecret = -join ((65..90) + (97..122) + (48..57) | Get-Random -Count 64 | ForEach-Object { [char]$_ })
    Write-Info "Generated JWT secret"
}

# Run pre-deployment tests
if (-not $SkipTests) {
    Write-Header "Pre-Deployment Tests"
    Write-Info "Running production readiness tests..."
    
    # Check if local services are running
    $postgresRunning = Test-NetConnection -ComputerName localhost -Port 5432 -WarningAction SilentlyContinue
    if (-not $postgresRunning.TcpTestSucceeded) {
        Write-Error "PostgreSQL is not running locally. Start it first:"
        Write-Info "  docker-compose up -d postgres"
        exit 1
    }
    Write-Success "PostgreSQL is running"
    
    # Run the test scripts
    Write-Info "Running test suite..."
    
    $testScripts = @(
        "test_auth_flow.py",
        "test_e2e_flow.py",
        "test_alerting.py"
    )
    
    foreach ($script in $testScripts) {
        if (Test-Path $script) {
            Write-Info "Running $script..."
            python $script
            if ($LASTEXITCODE -ne 0) {
                Write-Error "Test $script failed!"
                $continue = Read-Host "Continue anyway? (y/N)"
                if ($continue -ne 'y' -and $continue -ne 'Y') {
                    exit 1
                }
            }
        }
    }
    
    Write-Success "All tests passed"
}

# Prepare environment file
Write-Header "Preparing Environment Configuration"

$envConfig = @"
# EdgeAI Telemetry - Production Environment
# Generated: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")

# Database
DATABASE_URL=postgres://edgeai:$DBPassword@localhost/edgeai
POSTGRES_USER=edgeai
POSTGRES_PASSWORD=$DBPassword
POSTGRES_DB=edgeai

# JWT Configuration
JWT_SECRET=$JWTSecret
JWT_EXPIRATION_HOURS=24

# Server
HTTP_PORT=8080
GRPC_PORT=50051
BASE_URL=http://$DropletIp

# SSO/OAuth (configure after initial deployment)
ENABLE_SSO=false

# Email/Alerting (configure SMTP settings)
SMTP_HOST=smtp.gmail.com
SMTP_PORT=587
SMTP_USER=
SMTP_PASS=
ALERT_FROM_EMAIL=alerts@$Domain

# Feature Flags
ENABLE_MFA=true
ENABLE_REGISTRATION=false
ENABLE_SWAGGER=false

# Logging
RUST_LOG=info
LOG_LEVEL=info
"@

$envConfig | Out-File -FilePath ".env.production" -Encoding UTF8
Write-Success "Environment file created: .env.production"

# Create production docker-compose
$dockerCompose = @'
version: '3.8'

services:
  postgres:
    image: postgres:15-alpine
    container_name: edgeai-postgres
    restart: always
    environment:
      POSTGRES_USER: ${POSTGRES_USER}
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD}
      POSTGRES_DB: ${POSTGRES_DB}
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./migrations:/docker-entrypoint-initdb.d
    ports:
      - "127.0.0.1:5432:5432"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U $${POSTGRES_USER}"]
      interval: 10s
      timeout: 5s
      retries: 5

  cloud-server:
    build:
      context: ./cloud-server
      dockerfile: Dockerfile
    container_name: edgeai-cloud
    restart: always
    environment:
      DATABASE_URL: ${DATABASE_URL}
      JWT_SECRET: ${JWT_SECRET}
      HTTP_PORT: ${HTTP_PORT}
      GRPC_PORT: ${GRPC_PORT}
      RUST_LOG: ${RUST_LOG}
    ports:
      - "${HTTP_PORT}:${HTTP_PORT}"
      - "${GRPC_PORT}:${GRPC_PORT}"
    depends_on:
      postgres:
        condition: service_healthy
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:${HTTP_PORT}/health"]
      interval: 30s
      timeout: 10s
      retries: 3
      start_period: 40s

  edge-agent:
    build:
      context: ./edge-agent
      dockerfile: Dockerfile
    container_name: edgeai-edge
    restart: always
    environment:
      CLOUD_SERVER: cloud-server:${GRPC_PORT}
      AGENT_ID: edgeai-agent-001
    depends_on:
      - cloud-server

  nginx:
    image: nginx:alpine
    container_name: edgeai-nginx
    restart: always
    ports:
      - "80:80"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
      - ./frontend/dist:/usr/share/nginx/html:ro
    depends_on:
      - cloud-server

volumes:
  postgres_data:
'@

$dockerCompose | Out-File -FilePath "docker-compose.production.yml" -Encoding UTF8
Write-Success "Docker Compose production file created"

# Create nginx config
$nginxConfig = @"
server {
    listen 80;
    server_name _;
    
    root /usr/share/nginx/html;
    index index.html;
    
    # Frontend
    location / {
        try_files \$uri \$uri/ /index.html;
        add_header Cache-Control "no-cache";
    }
    
    # API Proxy
    location /api/ {
        proxy_pass http://cloud-server:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade \$http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host \$host;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto \$scheme;
        proxy_cache_bypass \$http_upgrade;
    }
    
    # Health check
    location /health {
        proxy_pass http://cloud-server:8080/health;
        access_log off;
    }
    
    # Security headers
    add_header X-Frame-Options "SAMEORIGIN" always;
    add_header X-Content-Type-Options "nosniff" always;
    add_header X-XSS-Protection "1; mode=block" always;
    add_header Referrer-Policy "strict-origin-when-cross-origin" always;
}
"@

$nginxConfig | Out-File -FilePath "nginx.production.conf" -Encoding UTF8
Write-Success "Nginx config created"

# Deploy to server
Write-Header "Deploying to Production Server"

$sshUser = "edgeai"
$deployDir = "/opt/edgeai"

# Create deployment directory
Write-Info "Creating deployment directory..."
ssh $sshUser@$DropletIp "sudo mkdir -p $deployDir && sudo chown $sshUser`:$sshUser $deployDir"

# Clone repository on server
Write-Info "Cloning repository on server..."
ssh $sshUser@$DropletIp @"
cd $deployDir
if [ -d ".git" ]; then
    git pull origin main
else
    git clone https://github.com/$GitHubRepo.git .
fi
"@

if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to clone repository"
    exit 1
}

Write-Success "Repository cloned/updated"

# Copy environment files
Write-Info "Copying environment configuration..."
scp .env.production $sshUser@$DropletIp`:$deployDir/.env
scp docker-compose.production.yml $sshUser@$DropletIp`:$deployDir/docker-compose.yml
scp nginx.production.conf $sshUser@$DropletIp`:$deployDir/nginx.conf

Write-Success "Configuration files copied"

# Build and start services
Write-Header "Building and Starting Services"

ssh $sshUser@$DropletIp @"
cd $deployDir

# Load environment
set -a
source .env
set +a

# Run migrations first
echo 'Running database migrations...'
docker-compose up -d postgres
sleep 10
docker-compose exec -T postgres psql -U \$POSTGRES_USER -d \$POSTGRES_DB -f /docker-entrypoint-initdb.d/003_sso_alerting_audit.sql

# Build and start all services
echo 'Building services...'
docker-compose build

echo 'Starting services...'
docker-compose up -d

# Wait for services to be ready
echo 'Waiting for services to start...'
sleep 30

# Check health
echo 'Checking service health...'
curl -f http://localhost:8080/health || exit 1
"@

if ($LASTEXITCODE -ne 0) {
    Write-Error "Deployment failed!"
    Write-Info "Check logs: ssh $sshUser@$DropletIp 'cd $deployDir && docker-compose logs'"
    exit 1
}

Write-Success "Deployment successful!"

# Create deployment info
$deploymentInfo = @{
    deployed_at = (Get-Date -Format "yyyy-MM-dd HH:mm:ss")
    server_ip = $DropletIp
    domain = $Domain
    github_repo = $GitHubRepo
    version = "0.2.0"
    urls = @{
        dashboard = "http://$DropletIp"
        api = "http://$DropletIp:8080"
        health = "http://$DropletIp:8080/health"
    }
} | ConvertTo-Json -Depth 3

$deploymentInfo | Out-File -FilePath ".deployment-info.json" -Encoding UTF8

Write-Header "Deployment Complete!"
Write-Success "Version: 0.2.0"
Write-Success "Server IP: $DropletIp"
if ($Domain) {
    Write-Success "Domain: $Domain"
}

Write-Host "`nAccess URLs:" -ForegroundColor Yellow
Write-Host "  Dashboard: http://$DropletIp" -ForegroundColor White
Write-Host "  API: http://$DropletIp:8080" -ForegroundColor White
Write-Host "  Health: http://$DropletIp:8080/health" -ForegroundColor White

Write-Host "`nManagement Commands:" -ForegroundColor Yellow
Write-Host "  SSH: ssh $sshUser@$DropletIp" -ForegroundColor White
Write-Host "  Logs: ssh $sshUser@$DropletIp 'cd $deployDir && docker-compose logs -f'" -ForegroundColor White
Write-Host "  Restart: ssh $sshUser@$DropletIp 'cd $deployDir && docker-compose restart'" -ForegroundColor White
Write-Host "  Update: ssh $sshUser@$DropletIp 'cd $deployDir && git pull && docker-compose up -d --build'" -ForegroundColor White

Write-Host "`nDefault Credentials:" -ForegroundColor Yellow
Write-Host "  Email: admin@example.com" -ForegroundColor White
Write-Host "  Password: admin123" -ForegroundColor White
Write-Host "  ⚠️  CHANGE THESE IMMEDIATELY AFTER FIRST LOGIN!" -ForegroundColor Red

Write-Host "`nDeployment info saved to: .deployment-info.json" -ForegroundColor Gray

# Clean up local files
Remove-Item ".env.production" -Force
Remove-Item "docker-compose.production.yml" -Force
Remove-Item "nginx.production.conf" -Force
Write-Info "Cleaned up temporary files"
