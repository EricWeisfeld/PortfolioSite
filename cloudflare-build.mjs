// Wrangler runs this before every deploy (wrangler.jsonc's build.command).
//
// On Cloudflare's build machines (Workers Builds, which sets WORKERS_CI) a
// fresh clone has no dist/public, and the machine has no Rust or dx. So this
// installs both, then builds the site. Anywhere else, build.ps1 or the GitHub
// workflow has already built it, and this only checks that it's there.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

if (!process.env.WORKERS_CI) {
  if (existsSync("dist/public/index.html")) process.exit(0);
  console.error("dist/public is missing. Run ./build.ps1 first, or ./deploy.ps1 to build and deploy.");
  process.exit(1);
}

// dx must match the dioxus version that Cargo.toml pins.
const dxVersion = readFileSync("Cargo.toml", "utf8").match(/^dioxus\s*=.*?"=([\d.]+)"/m)?.[1];
if (!dxVersion) throw new Error("Cargo.toml doesn't pin an exact dioxus version.");

const script = `
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
fi
# With no name, this installs what rust-toolchain.toml asks for.
rustup toolchain install

tools="$(mktemp -d)"
name=dx-x86_64-unknown-linux-gnu
base="https://github.com/DioxusLabs/dioxus/releases/download/v$DX_VERSION"
curl -sSfL "$base/$name.tar.gz" -o "$tools/$name.tar.gz"
curl -sSfL "$base/$name.sha256" -o "$tools/$name.sha256"
(cd "$tools" && sha256sum --check --ignore-missing "$name.sha256")
tar -xzf "$tools/$name.tar.gz" -C "$tools"

rm -rf dist target/dx
"$tools/dx" bundle --web --release --out-dir dist
`;
execFileSync("bash", ["-euo", "pipefail", "-c", script], {
  stdio: "inherit",
  env: { ...process.env, DX_VERSION: dxVersion },
});
