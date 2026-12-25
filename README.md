# DocAlert Tauri prototype

This is the Rust and Tauri desktop prototype. It supports signup, sign-in,
sign-out, and a home screen with document totals, upcoming expirations, and
document create, edit, and delete actions. CSV import/export, desktop alerts,
licensing, and updates still need to move over before it can replace Electron.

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

The prototype stores `database.sqlite` in Tauri's app data directory. On macOS,
that is `~/Library/Application Support/com.yogirajsinhparmar.docalert/`.
The `database.sqlite` file in this source folder is not opened by the current
build or imported automatically.

At startup, known older database layouts are backed up in the same app data
directory and migrated. The Electron layout's users and documents retain their
IDs and data. An early prototype layout had no passwords; accounts from that
layout still need a password reset before they can sign in. Local SQLite files
and their journals are ignored by Git.
