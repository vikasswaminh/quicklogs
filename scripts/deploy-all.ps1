#!/usr/bin/env pwsh
# Master Deployment Script - Complete EdgeAI Telemetry Deployment
# Runs all deployment steps in sequence

param(
    [Parameter(Mandatory=$false)]
    [string]$RepoName = "quicklogs",
    
    [Parameter(Mandatory=$false)]
    [string]$DropletName = "quicklogs-production",
    
    [Parameter(Mandatory=$false)]
    [string]$Region = "nyc3",
    
    [Parameter(Mandatory=$false)]
    [string]$Size = "s-2vcpu-4gb",
    
    [Parameter(Mandatory=$false)]
    [string]$Domain = "",
    
    [Parameter(Mandatory=$false)]
    [switch]$EnableBackups,
    
    [Parameter(Mandatory=$false)]
    [switch]$EnableMonitoring,
    
    [Parameter(Mandatory=$false)]
    [switch]$SkipTests,
    
    [Parameter(Mandatory=$false)]
    [switch]$SkipGitHub,
    
    [Parameter(Mandatory=$false)]
    [switch]$SkipDroplet,
    
    [Parameter(Mandatory=$false)]
    [switch]$SkipDeploy
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $scriptDir

function Write-Header($text) {
    Write-Host "`n" -NoNewline
    Write-Host "╔══════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
    Write-Host "║" -ForegroundColor Cyan -NoNewline
    Write-Host $text.PadLeft((50 + $text.Length) / 2).PadRight(62) -ForegroundColor White -NoNewline
    Write-Host "║" -ForegroundColor Cyan
    Write-Host "╚══════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
}

function Write-Success($text) {
    Write-Host "  ✅ $text" -ForegroundColor Green
}

function Write-Error($text) {
    Write-Host "  ❌ $text" -ForegroundColor Red
}

function Write-Info($text) {
    Write-Host "  ℹ️  $text" -ForegroundColor Yellow
}

function Write-Step($number, $text) {
    Write-Host "`n" -NoNewline
    Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Magenta
    Write-Host "  STEP $number`: $text" -ForegroundColor Magenta
    Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Magenta
}

# Clear screen and show banner
Clear-Host
Write-Host "`n"
Write-Host "    ███████╗██████╗  ██████╗ ███████╗ █████╗ ██╗" -ForegroundColor Cyan
Write-Host "    ██╔════╝██╔══██╗██╔═══██╗██╔════╝██╔══██╗██║" -ForegroundColor Cyan
Write-Host "    █████╗  ██║  ██║██║   ██║█████╗  ███████║██║" -ForegroundColor Cyan
Write-Host "    ██╔══╝  ██║  ██║██║   ██║██╔══╝  ██╔══██║██║" -ForegroundColor Cyan
Write-Host "    ███████╗██████╔╝╚██████╔╝███████╗██║  ██║███████╗" -ForegroundColor Cyan
Write-Host "    ╚══════╝╚═════╝  ╚═════╝ ╚══════╝╚═╝  ╚═╝╚══════╝" -ForegroundColor Cyan
Write-Host "`n"
Write-Header "EdgeAI Telemetry - Complete Deployment Pipeline"

# Pre-flight checks
Write-Step "0" "Pre-flight Checks"

Write-Info "Checking GitHub CLI..."
$ghVersion = gh --version 2>$null | Select-Object -First 1
if (-not $ghVersion) {
    Write-Error "GitHub CLI (gh) not found"
    Write-Info "Install: winget install --id GitHub.cli"
    exit 1
}
Write-Success $ghVersion

Write-Info "Checking DigitalOcean CLI..."
$doctlVersion = doctl version 2>$null | Select-Object -First 1
if (-not $doctlVersion) {
    Write-Error "DigitalOcean CLI (doctl) not found"
    Write-Info "Install: winget install DigitalOcean.doctl"
    exit 1
}
Write-Success $doctlVersion

Write-Info "Checking SSH..."
$sshVersion = ssh -V 2>&1
if (-not $sshVersion) {
    Write-Error "SSH client not found"
    exit 1
}
Write-Success "SSH client available"

Write-Info "Checking current directory..."
if (-not (Test-Path "..\cloud-server")) {
    Write-Error "Not in the correct directory. Please run from the scripts folder."
    exit 1
}
Write-Success "Directory structure verified"

# Deployment plan
Write-Host "`n"
Write-Header "Deployment Plan"
Write-Info "Repository Name: $RepoName"
Write-Info "Droplet Name: $DropletName"
Write-Info "Region: $Region"
Write-Info "Size: $Size"
Write-Info "Domain: $(if ($Domain) { $Domain } else { "(not configured)" })"
Write-Info "Backups: $(if ($EnableBackups) { "Enabled" } else { "Disabled" })"
Write-Info "Monitoring: $(if ($EnableMonitoring) { "Enabled" } else { "Disabled" })"

$estimatedCost = switch ($Size) {
    "s-1vcpu-1gb" { 6 }
    "s-1vcpu-2gb" { 12 }
    "s-2vcpu-4gb" { 24 }
    "s-4vcpu-8gb" { 48 }
    default { 24 }
}
$backupCost = if ($EnableBackups) { $estimatedCost * 0.2 } else { 0 }
$totalCost = $estimatedCost + $backupCost

Write-Info "Estimated Monthly Cost: `$$totalCost"

$continue = Read-Host "`nDo you want to proceed with deployment? (y/N)"
if ($continue -ne 'y' -and $continue -ne 'Y') {
    Write-Info "Deployment cancelled by user"
    exit 0
}

$startTime = Get-Date

# =============================================================================
# STEP 1: Create GitHub Repository
# =============================================================================
if (-not $SkipGitHub) {
    Write-Step "1" "Creating GitHub Repository"
    
    try {
        & ".\01-create-github-repo.ps1" -RepoName $RepoName -Visibility "public"
        
        if ($LASTEXITCODE -ne 0) {
            throw "GitHub repository creation failed"
        }
        
        Write-Success "GitHub repository created successfully"
    }
    catch {
        Write-Error "Failed to create GitHub repository: $_"
        $skip = Read-Host "Continue to next step? (y/N)"
        if ($skip -ne 'y' -and $skip -ne 'Y') {
            exit 1
        }
    }
} else {
    Write-Info "Skipping GitHub repository creation (use -SkipGitHub to skip)"
}

# =============================================================================
# STEP 2: Create DigitalOcean VM
# =============================================================================
if (-not $SkipDroplet) {
    Write-Step "2" "Creating DigitalOcean VM"
    
    try {
        $doArgs = @{
            DropletName = $DropletName
            Region = $Region
            Size = $Size
            EnableMonitoring = $EnableMonitoring
        }
        
        if ($EnableBackups) {
            $doArgs.EnableBackups = $true
        }
        
        & ".\02-create-do-vm.ps1" @doArgs
        
        if ($LASTEXITCODE -ne 0) {
            throw "DigitalOcean VM creation failed"
        }
        
        Write-Success "DigitalOcean VM created successfully"
    }
    catch {
        Write-Error "Failed to create DigitalOcean VM: $_"
        $skip = Read-Host "Continue to next step? (y/N)"
        if ($skip -ne 'y' -and $skip -ne 'Y') {
            exit 1
        }
    }
} else {
    Write-Info "Skipping DigitalOcean VM creation (use -SkipDroplet to skip)"
}

# =============================================================================
# STEP 3: Deploy to Production
# =============================================================================
if (-not $SkipDeploy) {
    Write-Step "3" "Deploying to Production"
    
    # Load saved info
    $dropletIp = ""
    $gitHubRepo = ""
    
    if (Test-Path ".do-droplet-info.json") {
        $doInfo = Get-Content ".do-droplet-info.json" | ConvertFrom-Json
        $dropletIp = $doInfo.droplet_ip
    }
    
    if (Test-Path ".github-repo-info.json") {
        $ghInfo = Get-Content ".github-repo-info.json" | ConvertFrom-Json
        $gitHubRepo = $ghInfo.full_name
    }
    
    if (-not $dropletIp) {
        $dropletIp = Read-Host "Enter the DigitalOcean droplet IP address"
    }
    
    if (-not $gitHubRepo) {
        $gitHubRepo = Read-Host "Enter the GitHub repository (format: username/repo)"
    }
    
    try {
        $deployArgs = @{
            DropletIp = $dropletIp
            GitHubRepo = $gitHubRepo
            SkipTests = $SkipTests
        }
        
        if ($Domain) {
            $deployArgs.Domain = $Domain
        }
        
        & ".\03-deploy-to-production.ps1" @deployArgs
        
        if ($LASTEXITCODE -ne 0) {
            throw "Production deployment failed"
        }
        
        Write-Success "Production deployment completed successfully"
    }
    catch {
        Write-Error "Failed to deploy to production: $_"
        exit 1
    }
} else {
    Write-Info "Skipping production deployment (use -SkipDeploy to skip)"
}

# =============================================================================
# DEPLOYMENT COMPLETE
# =============================================================================
$endTime = Get-Date
$duration = $endTime - $startTime

Write-Host "`n"
Write-Header "DEPLOYMENT COMPLETE!"

Write-Host "`n"
Write-Host "  ⏱️  Total Time: $($duration.Minutes)m $($duration.Seconds)s" -ForegroundColor Cyan
Write-Host ""

# Load deployment info
if (Test-Path ".deployment-info.json") {
    $deployInfo = Get-Content ".deployment-info.json" | ConvertFrom-Json
    
    Write-Host "  🌐 Access URLs:" -ForegroundColor Yellow
    Write-Host "     Dashboard: $($deployInfo.urls.dashboard)" -ForegroundColor White
    Write-Host "     API: $($deployInfo.urls.api)" -ForegroundColor White
    Write-Host "     Health: $($deployInfo.urls.health)" -ForegroundColor White
    Write-Host ""
    
    if ($deployInfo.domain) {
        Write-Host "  🔒 Domain: $($deployInfo.domain)" -ForegroundColor Yellow
    }
}

Write-Host "  📝 Management Commands:" -ForegroundColor Yellow
Write-Host "     SSH: ssh edgeai@$dropletIp" -ForegroundColor White
Write-Host "     Logs: ssh edgeai@$dropletIp 'cd /opt/edgeai && docker-compose logs -f'" -ForegroundColor White
Write-Host "     Restart: ssh edgeai@$dropletIp 'cd /opt/edgeai && docker-compose restart'" -ForegroundColor White
Write-Host ""

Write-Host "  ⚠️  IMPORTANT - Complete These Steps:" -ForegroundColor Red
Write-Host "     1. Open dashboard and login with admin@example.com / admin123" -ForegroundColor White
Write-Host "     2. CHANGE THE DEFAULT PASSWORD IMMEDIATELY" -ForegroundColor Red
Write-Host "     3. Configure SSO if needed (see SSO_OIDC_SETUP.md)" -ForegroundColor White
Write-Host "     4. Setup alert channels in the UI" -ForegroundColor White
Write-Host "     5. Review firewall rules: sudo ufw status" -ForegroundColor White
Write-Host ""

Write-Host "  📚 Documentation:" -ForegroundColor Yellow
Write-Host "     Scripts Guide: scripts\README.md" -ForegroundColor White
Write-Host "     API Docs: API.md" -ForegroundColor White
Write-Host "     SSO Setup: SSO_OIDC_SETUP.md" -ForegroundColor White
Write-Host ""

Write-Host "  💾 Saved Configuration Files:" -ForegroundColor Gray
if (Test-Path ".github-repo-info.json") { Write-Host "     - .github-repo-info.json" -ForegroundColor Gray }
if (Test-Path ".do-droplet-info.json") { Write-Host "     - .do-droplet-info.json" -ForegroundColor Gray }
if (Test-Path ".deployment-info.json") { Write-Host "     - .deployment-info.json" -ForegroundColor Gray }
Write-Host ""

Write-Host "  🎉 EdgeAI Telemetry is now live!" -ForegroundColor Green
Write-Host ""

# Save summary
$summary = @"
# EdgeAI Telemetry - Deployment Summary

**Deployed:** $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")
**Duration:** $($duration.Minutes)m $($duration.Seconds)s

## Configuration
- Repository: $RepoName
- Droplet: $DropletName
- Region: $Region
- Size: $Size
- Domain: $(if ($Domain) { $Domain } else { "Not configured" })

## Access
$(if (Test-Path ".deployment-info.json") {
    $info = Get-Content ".deployment-info.json" | ConvertFrom-Json
    "- Dashboard: $($info.urls.dashboard)"
    "- API: $($info.urls.api)"
    "- Health: $($info.urls.health)"
})

## Next Steps
1. [ ] Change default admin password
2. [ ] Configure SSO (optional)
3. [ ] Setup alert channels
4. [ ] Review security settings
5. [ ] Configure domain/SSL

## Commands
\`\`\`bash
# SSH to server
ssh edgeai@$dropletIp

# View logs
cd /opt/edgeai && docker-compose logs -f

# Restart services
cd /opt/edgeai && docker-compose restart

# Update application
cd /opt/edgeai && git pull && docker-compose up -d --build
\`\`\`
"@

$summary | Out-File -FilePath "DEPLOYMENT_SUMMARY.md" -Encoding UTF8
Write-Host "  📄 Summary saved to: DEPLOYMENT_SUMMARY.md" -ForegroundColor Gray
Write-Host ""
