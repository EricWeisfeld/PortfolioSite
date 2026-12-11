# Build the site and serve it at http://localhost:<Port>. dx rebuilds as files
# change and hot-reloads markup and styles. -Release serves an optimized build.
# -Plain turns off dx's interactive console, for running it without a terminal
# (such as Claude's preview), where the interactive one never starts serving.
param([int]$Port = 8090, [switch]$Release, [switch]$Plain)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/tools.ps1"
if (!$PortfolioDx) {
    Write-Host 'dx is not installed. Run Pairadox''s ./setup.ps1 first (tools.ps1 borrows its toolchain).' -ForegroundColor Red
    exit 1
}
$dxArgs = @('serve', '--web', '--port', $Port)
if ($Release) { $dxArgs += '--release' }
if ($Plain) { $dxArgs += @('--interactive', 'false') }
Push-Location $PSScriptRoot
try {
    & $PortfolioDx @dxArgs
    $code = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $code
