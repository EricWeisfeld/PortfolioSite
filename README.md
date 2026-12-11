# Portfolio

A one-page portfolio site built with Rust and Dioxus 0.7.10, compiled to WebAssembly.

## Fill it in

Everything the site says lives in [src/content.rs](src/content.rs):

- `PROFILE`: your name, role, intro, About paragraphs, skills, email and links. A link or email left as `""` is hidden.
- `PROJECTS`: one entry per project, with its screenshot, accent color, description, highlights and tech tags. Set `source` to a repository URL to show a Source button.

- `GODOT_GAMES`: games shown by screenshots instead of a live link. `gallery: Gallery::Wide` shows the first shot large with the rest beneath it; `Gallery::Phone` shows portrait phone screens side by side. Clicking a shot opens it larger (arrow keys page through, Escape closes).

Screenshots live in [assets/](assets/) (the Godot ones in [assets/godot/](assets/godot/)). To swap one, replace the file (16:10 works best) and keep the same name, or point `image: asset!("/assets/…")` at a new one. Styles are in [assets/main.css](assets/main.css).

## Run it

This project borrows the portable toolchain from `../Projects/Pairadox/.tools/toolchain` (same Rust and dx versions). [tools.ps1](tools.ps1) puts it on PATH for one PowerShell process only.

```powershell
./dev.ps1
```

Then open http://localhost:8090. dx rebuilds as files change and hot-reloads markup and styles.

## Hosting on Cloudflare Workers

The site is static files (HTML, JS, WebAssembly, CSS, images) served by Cloudflare Workers' static assets, with no Worker script. [wrangler.jsonc](wrangler.jsonc) points Cloudflare at `dist/public`.

**Automatic:** connect this repository in the Cloudflare dashboard (Workers & Pages → Create → import a repository). Keep the default deploy command, `npx wrangler deploy`, and leave the build command empty. Every push to `main` then builds and deploys. Cloudflare's build machines have no Rust, so wrangler first runs [cloudflare-build.mjs](cloudflare-build.mjs), which installs Rust and dx there and builds the site.

[.github/workflows/deploy.yml](.github/workflows/deploy.yml) also builds every push and pull request, as a check. It can deploy instead of Cloudflare's builds, if the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` repository secrets are set. Use one or the other, or every push deploys twice.

**From this computer:**

```powershell
./deploy.ps1
```

This builds with `build.ps1`, then runs `wrangler deploy`. The first run opens a browser to sign in to Cloudflare. To build without deploying, run `./build.ps1`; the output is in `dist/public`.

The site is served at `portfolio.<your-subdomain>.workers.dev`. To use your own domain, add it under the Worker's Settings → Domains & Routes in the dashboard.
