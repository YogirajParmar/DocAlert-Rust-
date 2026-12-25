# DocAlert Tauri prototype

This is the Rust and Tauri desktop prototype. It currently contains login and
signup screens, plus document commands and an unfinished home screen. It is not
ready to replace the Electron release or open an existing DocAlert database.

## Local setup

Install Node.js, Yarn 1, Rust, and the platform prerequisites for Tauri 2.
Use Yarn for this repository; `yarn.lock` is the dependency lockfile.

```sh
yarn install --frozen-lockfile
yarn dev:tauri
```

`yarn dev` starts only the Vite frontend. Rust commands need `yarn dev:tauri`.

## Checks and build

```sh
yarn build
cargo check --locked --manifest-path src-tauri/Cargo.toml
yarn build:tauri
```

`yarn build` checks TypeScript and builds the frontend. `yarn build:tauri`
builds the desktop application and requires the platform's Tauri build tools.

## Data during development

The prototype stores `database.sqlite` in Tauri's app data directory. Local
SQLite databases and related journal files are ignored by Git. Existing
prototype databases in this source folder are not moved automatically. The
prototype schema differs from the Electron app's schema; migration work is
required before using existing user data.
