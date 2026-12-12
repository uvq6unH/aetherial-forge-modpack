# Run this script in PowerShell as Administrator on the Windows Host PC
# Opens Windows Defender Firewall for Minecraft (25565/TCP) and Simple Voice Chat (24454/UDP)

$ErrorActionPreference = "Stop"

$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)
if (-not $isAdmin) {
    Write-Warning "Please run PowerShell as Administrator to add Windows Firewall rules."
    exit 1
}

Write-Host "Adding Windows Firewall rules for Aetherial Forge..." -ForegroundColor Cyan

New-NetFirewallRule -DisplayName "Aetherial Forge - Minecraft TCP 25565" `
    -Direction Inbound -Protocol TCP -LocalPort 25565 -Action Allow `
    -Profile Any -ErrorAction SilentlyContinue | Out-Null

New-NetFirewallRule -DisplayName "Aetherial Forge - VoiceChat UDP 24454" `
    -Direction Inbound -Protocol UDP -LocalPort 24454 -Action Allow `
    -Profile Any -ErrorAction SilentlyContinue | Out-Null

Write-Host "[OK] Opened Inbound ports: 25565/TCP and 24454/UDP." -ForegroundColor Green

try {
    $lanIp = (Get-NetIPAddress -AddressFamily IPv4 |
        Where-Object { $_.InterfaceAlias -notmatch "Loopback|vEthernet" -and $_.IPAddress -match "^(192\.168\.|10\.|172\.)" } |
        Select-Object -First 1 -ExpandProperty IPAddress)
    if ($lanIp) {
        Write-Host "Your Host LAN IP (use this in Router Port Forwarding): $lanIp" -ForegroundColor Yellow
    }
} catch {}

try {
    $pubIp = (Invoke-RestMethod -Uri "https://api.ipify.org" -TimeoutSec 5)
    if ($pubIp) {
        Write-Host "Your Public IPv4 (check if it matches your Router WAN IP — if different, ISP uses CGNAT): $pubIp" -ForegroundColor Yellow
    }
} catch {
    Write-Host "Could not fetch public IP automatically." -ForegroundColor DarkGray
}
