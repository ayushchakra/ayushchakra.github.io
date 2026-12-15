# ayushchakra.github.io

My personal portfolio, built with [Dioxus](https://dioxuslabs.com) (Rust → WebAssembly) and deployed to GitHub Pages.

## Editing content

All content lives in `content/` and is compiled into the site at build time by `build.rs`:

- **Projects** — `content/projects/(N) Title.md`. `N` sets the order and the URL slug
  (`(3) Hole in the Camera.md` → `/projects/3-hole-in-the-camera`). Front matter:

  ```yaml
  ---
  name: Hole in the Camera
  tools: [Python, Neural Network]
  image: https://i.imgur.com/fsxZ60Y.png   # optional cover image
  description: One-sentence summary shown on the project card.
  draft: true                              # optional: hide from the project grid
  ---
  ```

  Projects with an empty `description` are treated as drafts: they still get a page but
  don't appear in the grid. Files without front matter are ignored.
- **About page** — `content/about.md`.
- **CV** — edit `cv/main.tex` and build it with LaTeX Workshop in VS Code (uses
  [Tectonic](https://tectonic-typesetting.github.io); see `.vscode/settings.json`). The site's
  `/cv` page embeds the generated `cv/main.pdf`, so commit that PDF after rebuilding.
- **Name, tagline, links** — constants at the top of `src/main.rs`.
- **Styling** — `assets/main.css` (colors are CSS variables at the top; dark mode is automatic).

## Running locally

```sh
# one-time: the Rust version is pinned in rust-toolchain.toml and installs automatically
curl -sSL https://dioxus.dev/install.sh | bash   # or: cargo install dioxus-cli@0.7.10 --locked

dx serve                       # dev server with hot reload at http://localhost:8080
dx bundle --web --release      # production build in target/dx/portfolio/release/web/public
```

## Deploying

Pushing to `main` runs `.github/workflows/deploy.yml`, which builds the site and publishes it
to GitHub Pages. (Repo **Settings → Pages → Source** must be set to **GitHub Actions**.)
