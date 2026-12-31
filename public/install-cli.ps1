<#
.SYNOPSIS
    Installs Altair CLI (standalone, no GUI) via its official Inno Setup installer with SHA-256 verification.
.EXAMPLE
    irm https://altair.gerstudio.com/install-cli.ps1 | iex
#>
param(
    [string]$Version = "",
    [switch]$AllUsers
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "dcryptoniun/AltairAppStore"
$ApiUrl = if ($Version) {
    $CleanVer = $Version.Trim().TrimStart("v")
    if ($CleanVer -notmatch '^[A-Za-z0-9._-]+$') {
        throw "Invalid version string: $Version"
    }
    "https://api.github.com/repos/$Repo/releases/tags/v$CleanVer"
} else {
    "https://api.github.com/repos/$Repo/releases/latest"
}

Write-Host "Checking latest Altair CLI release..." -ForegroundColor Cyan
$Release = Invoke-RestMethod -Uri $ApiUrl -Headers @{ "User-Agent" = "Altair-CLI-Bootstrap" }
$Tag = $Release.tag_name

$SetupAsset = $Release.assets | Where-Object {
    $_.name -match '^altair-cli-v.+-windows-x64-setup\.exe$' -and
    $_.browser_download_url -like "https://github.com/$Repo/*"
} | Select-Object -First 1

$SumsAsset = $Release.assets | Where-Object {
    $_.name -ieq "SHA256SUMS.txt" -and
    $_.browser_download_url -like "https://github.com/$Repo/*"
} | Select-Object -First 1

if (-not $SetupAsset) {
    throw "Release $Tag does not include a standalone altair-cli setup installer yet."
}
if (-not $SumsAsset) {
    throw "Release $Tag is missing SHA256SUMS.txt; aborting fail-closed."
}

$TmpDir = Join-Path $env:TEMP ("altair-cli-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    $SumsPath = Join-Path $TmpDir "SHA256SUMS.txt"
    $SetupPath = Join-Path $TmpDir $SetupAsset.name

    Write-Host "Downloading $($SetupAsset.name) ($Tag)..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $SumsAsset.browser_download_url -OutFile $SumsPath -UseBasicParsing
    Invoke-WebRequest -Uri $SetupAsset.browser_download_url -OutFile $SetupPath -UseBasicParsing

    $Expected = $null
    foreach ($Line in (Get-Content -Path $SumsPath)) {
        if ($Line.Trim() -match '^([a-fA-F0-9]{64})\s+\*?(.+)$') {
            if ($Matches[2].Trim() -ieq $SetupAsset.name) {
                $Expected = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $Expected) {
        throw "No valid SHA-256 entry found for $($SetupAsset.name) in SHA256SUMS.txt."
    }

    $Actual = (Get-FileHash -Path $SetupPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected) {
        throw "SHA-256 mismatch for $($SetupAsset.name) (expected $Expected, got $Actual)."
    }
    Write-Host "SHA-256 verified ($($Expected.Substring(0, 12))...)." -ForegroundColor Green

    $ScopeFlag = if ($AllUsers) { "/ALLUSERS" } else { "/CURRENTUSER" }
    $InstallerArgs = @("/VERYSILENT", "/NORESTART", $ScopeFlag, "/TASKS=addtopath")
    Write-Host "Running Altair CLI installer ($ScopeFlag)..." -ForegroundColor Cyan
    $Proc = Start-Process -FilePath $SetupPath -ArgumentList $InstallerArgs -Wait -PassThru
    if ($Proc.ExitCode -ne 0) {
        throw "Installer exited with code $($Proc.ExitCode)."
    }

    # Refresh PATH in the current shell so `altair` works immediately.
    $MachinePath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $env:Path = (@($UserPath, $MachinePath) | Where-Object { $_ }) -join ";"

    Write-Host "Altair CLI ($Tag) installed! Try: altair --help  or  altair install gui" -ForegroundColor Green
}
finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
