# DocAlert

The Rust and Tauri desktop app supports signup, sign-in, sign-out, document
management, totals, upcoming expirations, CSV import/export, authenticated
password changes, desktop expiry reminders, and signed updates. Licensing is
deferred while the Electron feature is under development. Verified account
recovery is also deferred; the Electron email-only reset flow is not used.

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
builds the desktop application and requires the platform's Tauri build tools
and an update signing key (see below).

## Windows installer from GitHub Actions

Push a `work/` branch to this repository. The **Windows installer** workflow
builds an NSIS `.exe` on a Windows runner, so no Rust or C++ build tools are
needed on your Windows PC. Download the `DocAlert-Windows-NSIS-*` artifact from
the completed run's **Artifacts** section in GitHub Actions. The workflow does
not publish a GitHub release or change the `main` branch.

Without repository secret `TAURI_SIGNING_PRIVATE_KEY`, the workflow builds an
installer without an update signature. For signed updater artifacts, set that
secret to the private key matching the public key in `tauri.conf.json` and,
if the key has a password, set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Never
commit the private key. This workflow does not code sign the Windows installer.

## Reminders

While signed in with the home screen open, the app checks for documents expiring
today through the next 15 days. It checks on opening the screen and every hour,
and sends at most one desktop reminder per document per day. Reminders do not
run while the app is closed or signed out.

## Signed releases

The updater checks the latest GitHub release in `YogirajParmar/notifyer-mono-repo`
for `latest.json`. Electron update files cannot update a Tauri installation.
The updater only becomes active after the first signed Tauri release includes
both updater artifacts and `latest.json`.

The signing private key for this checkout is in `.local-release/docalert.key`
and is excluded from Git. Store a secure copy outside the repository before
releasing. Keep the same private key for future releases. To build with it:

```sh
TAURI_SIGNING_PRIVATE_KEY="$(pwd)/.local-release/docalert.key" yarn build:tauri
```

Use a higher version in `package.json`, `src-tauri/Cargo.toml`, and
`src-tauri/tauri.conf.json` for each release. After building each target, create
the static update feed from the signed updater bundles, for example:

```sh
python3 scripts/make_update_manifest.py --version 0.2.0 --tag v0.2.0 \
  --asset darwin-aarch64=src-tauri/target/release/bundle/macos/DocAlert.app.tar.gz \
  --output latest.json
```

Upload the bundle, its `.sig` file, and `latest.json` as assets of that GitHub
release. Add one `--asset` per platform to include all supported builds in the
feed. The public verification key is configured in `src-tauri/tauri.conf.json`.

## Persistent database

The Rust app now opens Electron's existing `database.sqlite` in the per-user
DocAlert data directory. On macOS this is
`~/Library/Application Support/docalert/database.sqlite`; on Windows it is
`%APPDATA%\docalert\database.sqlite`. The database is outside the installation
directory, so replacing or updating the app preserves it.

If there is no Electron database but an earlier Rust build created one under
`com.yogirajsinhparmar.docalert`, the app takes a consistent SQLite snapshot
into the Electron location. The old Rust file is retained. If both files exist,
the Electron file takes precedence and neither file is overwritten. The source
folder's `database.sqlite` is not used.

At first startup, known older schemas are backed up as
`database.pre-migration-*.sqlite` beside the active database and migrated in
place. User and document IDs and records are preserved. This schema upgrade is
intended for the Rust app; keep the backup if you need to return to Electron.
Close Electron before the Rust app's first launch, and do not run both against
the same database after migration.
Local SQLite files and their journals are ignored by Git.

## Persistent logs

The app writes startup, database, and command errors to `docalert.log` in
Tauri's app log directory:

- macOS: `~/Library/Logs/com.yogirajsinhparmar.docalert/docalert.log`
- Windows: `%LOCALAPPDATA%\com.yogirajsinhparmar.docalert\logs\docalert.log`

Logs rotate at 5 MB and retain up to six files. The app does not intentionally
log passwords or CSV contents. The same messages also go to stdout during
development.
