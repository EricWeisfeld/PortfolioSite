# Build the site and deploy it to Cloudflare Workers from this computer.
# Pushing to main does the same through GitHub Actions; this is for deploying
# without a push. The first run opens a browser to sign in to Cloudflare.
$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/build.ps1"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Push-Location $PSScriptRoot
try {
    npx --yes wrangler@4 deploy
    $code = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $code
