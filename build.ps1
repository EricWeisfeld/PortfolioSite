# Build the optimized static site into dist/. Everything in dist/public can be
# uploaded as-is to any static host (Cloudflare Pages, GitHub Pages, Netlify,
# or the server that hosts the games).
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/tools.ps1"
if (!$PortfolioDx) {
    Write-Host 'dx is not installed. Run Pairadox''s ./setup.ps1 first (tools.ps1 borrows its toolchain).' -ForegroundColor Red
    exit 1
}
Push-Location $PSScriptRoot
try {
    # dx keeps files from earlier builds in its staging folder and dist, so
    # start both empty: only this build's files get deployed.
    foreach ($stale in 'dist', 'target/dx/portfolio/release/web') {
        if (Test-Path -LiteralPath $stale) { Remove-Item -Recurse -Force -LiteralPath $stale }
    }
    & $PortfolioDx bundle --web --release --out-dir dist
    $code = $LASTEXITCODE
} finally {
    Pop-Location
}
if ($code -eq 0) { Write-Host "Built: $PSScriptRoot\dist\public" -ForegroundColor Green }
exit $code
