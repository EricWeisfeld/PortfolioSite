# Dot-source this (". ./tools.ps1") to put Rust, GCC and dx on PATH for the
# current PowerShell process only. System PATH is never changed.
#
# This project has no toolchain of its own: it borrows the portable one that
# Pairadox's setup.ps1 installs (same Rust and dx versions). If this folder
# ever gets its own .tools/toolchain, that one wins. Without either, the
# system's cargo and dx are used.
$candidates = @(
    (Join-Path $PSScriptRoot '.tools/toolchain'),
    (Join-Path $PSScriptRoot '../Projects/Pairadox/.tools/toolchain')
)
$PortfolioToolRoot = $candidates | Where-Object { Test-Path -LiteralPath (Join-Path $_ 'cargo/bin/cargo.exe') } | Select-Object -First 1
if ($PortfolioToolRoot) {
    $PortfolioToolRoot = (Resolve-Path -LiteralPath $PortfolioToolRoot).Path
    $env:CARGO_HOME = Join-Path $PortfolioToolRoot 'cargo'
    $env:RUSTUP_HOME = Join-Path $PortfolioToolRoot 'rustup'
    $paths = @((Join-Path $env:CARGO_HOME 'bin'), (Join-Path $PortfolioToolRoot 'winlibs/mingw64/bin'))
    $current = $env:PATH -split ';'
    $env:PATH = ((@($paths | Where-Object { $current -notcontains $_ }) + $current) -join ';')
    $PortfolioDx = Join-Path $PortfolioToolRoot 'dx/dx.exe'
}
if (!$PortfolioDx -or !(Test-Path -LiteralPath $PortfolioDx)) {
    $PortfolioDx = (Get-Command dx -ErrorAction SilentlyContinue).Source
}
