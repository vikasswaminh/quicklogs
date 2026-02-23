#!/usr/bin/env pwsh
# Create GitHub Repository for EdgeAI Telemetry
# Prerequisites: gh CLI installed and authenticated

param(
    [Parameter(Mandatory=$false)]
    [string]$RepoName = "quicklogs",
    
    [Parameter(Mandatory=$false)]
    [string]$Description = "EdgeAI Telemetry - Edge-first SIEM with 98% cost reduction",
    
    [Parameter(Mandatory=$false)]
    [ValidateSet("public", "private")]
    [string]$Visibility = "public",
    
    [Parameter(Mandatory=$false)]
    [switch]$AddCollaborators,
    
    [Parameter(Mandatory=$false)]
    [string[]]$Collaborators = @()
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

Write-Header "GitHub Repository Setup for EdgeAI Telemetry"

# Check if gh CLI is installed
Write-Info "Checking GitHub CLI..."
$ghVersion = gh --version 2>$null
if (-not $ghVersion) {
    Write-Error "GitHub CLI (gh) not found. Please install it first:"
    Write-Info "  winget install --id GitHub.cli"
    exit 1
}
Write-Success "GitHub CLI found"

# Check authentication
Write-Info "Checking GitHub authentication..."
$authStatus = gh auth status 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Error "Not authenticated to GitHub"
    Write-Info "Please run: gh auth login"
    exit 1
}
Write-Success "Authenticated to GitHub"

# Get current user
$gitUser = gh api user -q '.login'
Write-Info "GitHub user: $gitUser"

# Check if repo already exists
Write-Info "Checking if repository '$RepoName' exists..."
$repoExists = gh repo view "$gitUser/$RepoName" 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Error "Repository '$RepoName' already exists!"
    $overwrite = Read-Host "Do you want to delete and recreate it? (y/N)"
    if ($overwrite -eq 'y' -or $overwrite -eq 'Y') {
        Write-Info "Deleting existing repository..."
        gh repo delete "$gitUser/$RepoName" --yes
        Write-Success "Repository deleted"
    } else {
        Write-Info "Using existing repository"
        $repoUrl = "https://github.com/$gitUser/$RepoName"
        Write-Success "Repository URL: $repoUrl"
        
        # Update remote
        git remote remove origin 2>$null
        git remote add origin $repoUrl
        Write-Success "Git remote updated"
        exit 0
    }
}

# Create repository
Write-Header "Creating Repository"
Write-Info "Name: $RepoName"
Write-Info "Description: $Description"
Write-Info "Visibility: $Visibility"

$createArgs = @(
    "repo", "create", $RepoName,
    "--$Visibility",
    "--description", $Description,
    "--source", ".",
    "--remote", "origin",
    "--push"
)

if ($Visibility -eq "private") {
    Write-Info "Creating private repository..."
} else {
    Write-Info "Creating public repository..."
}

# Create the repository
gh @createArgs

if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to create repository"
    exit 1
}

$repoUrl = "https://github.com/$gitUser/$RepoName"
Write-Success "Repository created: $repoUrl"

# Add topics
Write-Info "Adding repository topics..."
gh repo edit "$gitUser/$RepoName" --add-topic "siem,security,edge-computing,telemetry,rust,react,postgresql"
Write-Success "Topics added"

# Enable features
Write-Info "Configuring repository features..."

# Enable issues
gitHub repo edit "$gitUser/$RepoName" --enable-issues
Write-Success "Issues enabled"

# Enable wiki
gh repo edit "$gitUser/$RepoName" --enable-wiki
Write-Success "Wiki enabled"

# Enable discussions
gh repo edit "$gitUser/$RepoName" --enable-discussions
Write-Success "Discussions enabled"

# Add collaborators if specified
if ($AddCollaborators -and $Collaborators.Count -gt 0) {
    Write-Header "Adding Collaborators"
    foreach ($collab in $Collaborators) {
        Write-Info "Adding $collab..."
        gh repo invite "$gitUser/$RepoName" --user $collab --role push
        if ($LASTEXITCODE -eq 0) {
            Write-Success "Added $collab"
        } else {
            Write-Error "Failed to add $collab"
        }
    }
}

# Create initial release
Write-Info "Creating v0.2.0 release..."
gh release create v0.2.0 \
    --title "v0.2.0 - Enterprise Features" \
    --notes "Complete enterprise SIEM platform with SSO, MFA, RBAC, Alerting, and Audit Logging" \
    --latest
Write-Success "Release v0.2.0 created"

Write-Header "Repository Setup Complete!"
Write-Success "Repository URL: $repoUrl"
Write-Success "Clone URL: git@github.com:$gitUser/$RepoName.git"

Write-Host "`nNext steps:" -ForegroundColor Yellow
Write-Host "  1. Review repository: $repoUrl" -ForegroundColor White
Write-Host "  2. Run DigitalOcean VM setup: .\02-create-do-vm.ps1" -ForegroundColor White
Write-Host "  3. Deploy: .\03-deploy-to-production.ps1" -ForegroundColor White

# Save repo info for next scripts
$repoInfo = @{
    repo_name = $RepoName
    repo_url = $repoUrl
    git_user = $gitUser
    full_name = "$gitUser/$RepoName"
} | ConvertTo-Json

$repoInfo | Out-File -FilePath ".github-repo-info.json" -Encoding UTF8
Write-Info "Repository info saved to .github-repo-info.json"
