#!/usr/bin/env pwsh
# Create DigitalOcean VM for EdgeAI Telemetry
# Prerequisites: doctl CLI installed and authenticated

param(
    [Parameter(Mandatory=$false)]
    [string]$DropletName = "quicklogs-production",
    
    [Parameter(Mandatory=$false)]
    [string]$Region = "nyc3",
    
    [Parameter(Mandatory=$false)]
    [string]$Size = "s-2vcpu-4gb",
    
    [Parameter(Mandatory=$false)]
    [string]$Image = "ubuntu-22-04-x64",
    
    [Parameter(Mandatory=$false)]
    [string]$SSHKeyName = "",
    
    [Parameter(Mandatory=$false)]
    [switch]$EnableMonitoring,
    
    [Parameter(Mandatory=$false)]
    [switch]$EnableBackups,
    
    [Parameter(Mandatory=$false)]
    [string[]]$Tags = @("edgeai", "siem", "production")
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

Write-Header "DigitalOcean VM Setup for EdgeAI Telemetry"

# Check if doctl is installed
Write-Info "Checking DigitalOcean CLI..."
$doctlVersion = doctl version 2>$null
if (-not $doctlVersion) {
    Write-Error "DigitalOcean CLI (doctl) not found. Please install it first:"
    Write-Info "  winget install DigitalOcean.doctl"
    exit 1
}
Write-Success "doctl found: $doctlVersion"

# Check authentication
Write-Info "Checking DigitalOcean authentication..."
$accountInfo = doctl account get -o json 2>$null | ConvertFrom-Json
if (-not $accountInfo) {
    Write-Error "Not authenticated to DigitalOcean"
    Write-Info "Please run: doctl auth init"
    exit 1
}
Write-Success "Authenticated as: $($accountInfo.email)"

# Validate region
Write-Info "Validating region '$Region'..."
$validRegions = doctl compute region list -o json | ConvertFrom-Json | Select-Object -ExpandProperty slug
if ($Region -notin $validRegions) {
    Write-Error "Invalid region: $Region"
    Write-Info "Available regions: $($validRegions -join ', ')"
    exit 1
}
Write-Success "Region '$Region' is valid"

# Get or create SSH key
Write-Header "SSH Key Setup"
$sshKeys = doctl compute ssh-key list -o json | ConvertFrom-Json

if ($SSHKeyName) {
    $selectedKey = $sshKeys | Where-Object { $_.name -eq $SSHKeyName }
    if (-not $selectedKey) {
        Write-Error "SSH key '$SSHKeyName' not found"
        exit 1
    }
} else {
    if ($sshKeys.Count -eq 0) {
        Write-Info "No SSH keys found. Let's create one..."
        $keyName = Read-Host "Enter a name for the new SSH key"
        $keyPath = "$env:USERPROFILE\.ssh\$keyName"
        
        # Generate SSH key
        ssh-keygen -t ed25519 -f $keyPath -N '""' -C "edgeai@$env:COMPUTERNAME"
        
        # Add to DigitalOcean
        $publicKey = Get-Content "$keyPath.pub"
        $selectedKey = doctl compute ssh-key create $keyName --public-key $publicKey -o json | ConvertFrom-Json
        Write-Success "SSH key created and added to DigitalOcean"
    } else {
        Write-Info "Available SSH keys:"
        $sshKeys | ForEach-Object { Write-Host "  - $($_.name) (ID: $($_.id))" }
        
        if ($sshKeys.Count -eq 1) {
            $selectedKey = $sshKeys[0]
            Write-Info "Using only available key: $($selectedKey.name)"
        } else {
            $keyName = Read-Host "Enter the name of the SSH key to use"
            $selectedKey = $sshKeys | Where-Object { $_.name -eq $keyName }
            if (-not $selectedKey) {
                Write-Error "SSH key not found"
                exit 1
            }
        }
    }
}

Write-Success "Using SSH key: $($selectedKey.name) (ID: $($selectedKey.id))"

# Check if droplet already exists
Write-Info "Checking if droplet '$DropletName' exists..."
$existingDroplet = doctl compute droplet get $DropletName -o json 2>$null | ConvertFrom-Json

if ($existingDroplet) {
    Write-Error "Droplet '$DropletName' already exists!"
    Write-Info "IP: $($existingDroplet.networks.v4 | Where-Object { $_.type -eq 'public' } | Select-Object -ExpandProperty ip_address)"
    
    $recreate = Read-Host "Do you want to destroy and recreate it? (y/N)"
    if ($recreate -eq 'y' -or $recreate -eq 'Y') {
        Write-Info "Destroying existing droplet..."
        doctl compute droplet delete $DropletName --force
        Write-Success "Droplet destroyed"
        
        # Wait for deletion
        Write-Info "Waiting for deletion to complete..."
        Start-Sleep -Seconds 10
    } else {
        Write-Info "Using existing droplet"
        $dropletIp = $existingDroplet.networks.v4 | Where-Object { $_.type -eq 'public' } | Select-Object -ExpandProperty ip_address
        
        # Save droplet info
        $dropletInfo = @{
            droplet_name = $DropletName
            droplet_ip = $dropletIp
            droplet_id = $existingDroplet.id
            ssh_key_id = $selectedKey.id
            region = $Region
        } | ConvertTo-Json
        
        $dropletInfo | Out-File -FilePath ".do-droplet-info.json" -Encoding UTF8
        
        Write-Success "Droplet info saved"
        exit 0
    }
}

# Create cloud-init script
Write-Header "Creating Cloud-Init Configuration"
$cloudInit = @"'
#cloud-config
packages:
  - docker.io
  - docker-compose
  - postgresql-client
  - git
  - curl
  - htop
  - fail2ban
  - ufw

users:
  - name: edgeai
    groups: sudo, docker
    shell: /bin/bash
    sudo: ['ALL=(ALL) NOPASSWD:ALL']
    ssh_authorized_keys:
      - $(Get-Content "$env:USERPROFILE\.ssh\$($selectedKey.name).pub" -ErrorAction SilentlyContinue)

runcmd:
  # Configure firewall
  - ufw default deny incoming
  - ufw default allow outgoing
  - ufw allow ssh
  - ufw allow 80/tcp
  - ufw allow 443/tcp
  - ufw allow 8080/tcp
  - ufw allow 50051/tcp
  - ufw --force enable
  
  # Configure fail2ban
  - systemctl enable fail2ban
  - systemctl start fail2ban
  
  # Setup Docker
  - systemctl enable docker
  - systemctl start docker
  - usermod -aG docker edgeai
  
  # Create app directory
  - mkdir -p /opt/edgeai
  - chown edgeai:edgeai /opt/edgeai
  
  # Set kernel parameters for performance
  - echo 'vm.swappiness=10' >> /etc/sysctl.conf
  - echo 'vm.dirty_ratio=40' >> /etc/sysctl.conf
  - sysctl -p
  
  # Create swap file
  - fallocate -l 2G /swapfile
  - chmod 600 /swapfile
  - mkswap /swapfile
  - swapon /swapfile
  - echo '/swapfile none swap sw 0 0' >> /etc/fstab

final_message: "EdgeAI Telemetry server is ready!"
"'@

$cloudInitPath = ".cloud-init.yaml"
$cloudInit | Out-File -FilePath $cloudInitPath -Encoding UTF8
Write-Success "Cloud-init config created: $cloudInitPath"

# Create droplet
Write-Header "Creating DigitalOcean Droplet"
Write-Info "Name: $DropletName"
Write-Info "Region: $Region"
Write-Info "Size: $Size"
Write-Info "Image: $Image"
Write-Info "SSH Key: $($selectedKey.name)"

$createArgs = @(
    "compute", "droplet", "create", $DropletName,
    "--region", $Region,
    "--size", $Size,
    "--image", $Image,
    "--ssh-keys", $selectedKey.id,
    "--user-data-file", $cloudInitPath,
    "--wait"
)

# Add optional flags
if ($EnableMonitoring) {
    $createArgs += "--enable-monitoring"
    Write-Info "Monitoring enabled"
}

if ($EnableBackups) {
    $createArgs += "--enable-backups"
    Write-Info "Backups enabled"
}

foreach ($tag in $Tags) {
    $createArgs += "--tag-name"
    $createArgs += $tag
}

Write-Info "Creating droplet (this may take 2-3 minutes)..."
doctl @createArgs

if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to create droplet"
    exit 1
}

# Get droplet info
Write-Info "Retrieving droplet information..."
$droplet = doctl compute droplet get $DropletName -o json | ConvertFrom-Json
$dropletIp = $droplet.networks.v4 | Where-Object { $_.type -eq 'public' } | Select-Object -ExpandProperty ip_address

Write-Success "Droplet created successfully!"
Write-Success "Droplet ID: $($droplet.id)"
Write-Success "Public IP: $dropletIp"
Write-Success "Private IP: $($droplet.networks.v4 | Where-Object { $_.type -eq 'private' } | Select-Object -ExpandProperty ip_address)"

# Save droplet info
$dropletInfo = @{
    droplet_name = $DropletName
    droplet_ip = $dropletIp
    droplet_id = $droplet.id
    ssh_key_id = $selectedKey.id
    region = $Region
    size = $Size
    created_at = (Get-Date -Format "yyyy-MM-dd HH:mm:ss")
} | ConvertTo-Json

$dropletInfo | Out-File -FilePath ".do-droplet-info.json" -Encoding UTF8
Write-Success "Droplet info saved to .do-droplet-info.json"

# Wait for cloud-init
Write-Header "Waiting for Server Setup"
Write-Info "Waiting for cloud-init to complete (this may take 3-5 minutes)..."
Write-Info "You can monitor progress with: ssh edgeai@$dropletIp 'tail -f /var/log/cloud-init-output.log'"

$maxAttempts = 30
$attempt = 0
$ready = $false

while ($attempt -lt $maxAttempts -and -not $ready) {
    Start-Sleep -Seconds 10
    $attempt++
    
    Write-Info "Attempt $attempt/$maxAttempts - Checking if server is ready..."
    
    # Try SSH connection
    $sshResult = ssh -o ConnectTimeout=5 -o StrictHostKeyChecking=no edgeai@$dropletIp "echo 'ready'" 2>&1
    if ($sshResult -eq "ready") {
        $ready = $true
        Write-Success "Server is ready!"
    }
}

if (-not $ready) {
    Write-Error "Server didn't become ready in time"
    Write-Info "You can check the status manually:"
    Write-Info "  ssh edgeai@$dropletIp"
    exit 1
}

# Verify installation
Write-Info "Verifying installation..."
$dockerVersion = ssh edgeai@$dropletIp "docker --version" 2>&1
Write-Success "Docker installed: $dockerVersion"

$pgVersion = ssh edgeai@$dropletIp "psql --version" 2>&1
Write-Success "PostgreSQL client installed: $pgVersion"

Write-Header "DigitalOcean VM Setup Complete!"
Write-Success "Droplet Name: $DropletName"
Write-Success "Public IP: $dropletIp"
Write-Success "SSH Access: ssh edgeai@$dropletIp"

Write-Host "`nFirewall Configuration:" -ForegroundColor Yellow
Write-Host "  - SSH (22): ALLOW" -ForegroundColor White
Write-Host "  - HTTP (80): ALLOW" -ForegroundColor White
Write-Host "  - HTTPS (443): ALLOW" -ForegroundColor White
Write-Host "  - API (8080): ALLOW" -ForegroundColor White
Write-Host "  - gRPC (50051): ALLOW" -ForegroundColor White

Write-Host "`nNext steps:" -ForegroundColor Yellow
Write-Host "  1. Test SSH: ssh edgeai@$dropletIp" -ForegroundColor White
Write-Host "  2. Deploy application: .\03-deploy-to-production.ps1" -ForegroundColor White
Write-Host "  3. Configure DNS: Point your domain to $dropletIp" -ForegroundColor White

# Clean up
Remove-Item $cloudInitPath -Force
Write-Info "Cleaned up temporary files"
