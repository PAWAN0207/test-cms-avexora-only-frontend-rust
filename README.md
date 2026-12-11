# Safar — a tiny Rust travel journal

A two-page, responsive frontend served by a small Rust + Axum web server. The pages are `Home` (`/`) and `Journal` (`/journal`); both share the same header, footer, and stylesheet.

## Run locally

You need Rust and Cargo installed.

```powershell
cargo run
```

Then open [http://localhost:3000](http://localhost:3000). Set `PORT` to use another port.

## Put it on GitHub

Create an empty repository on GitHub, then run these commands from this folder (replace the URL):

```powershell
git init
git add .
git commit -m "Build Safar Rust website"
git branch -M main
git remote add origin https://github.com/YOUR-NAME/YOUR-REPO.git
git push -u origin main
```

## Deploy on Render

1. Push this folder to GitHub.
2. In Render, choose **New → Blueprint**, connect that repository, and select `render.yaml`.
3. Render builds the Docker image and deploys the Rust server. Open the URL Render gives you.

The included Dockerfile builds the app and listens on Render's `PORT`. The photos and web fonts are loaded from Unsplash and Google Fonts, so those assets need an internet connection in the browser.
