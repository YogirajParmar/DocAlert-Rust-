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

## Pull request checks

Pull requests targeting `develop` or `main` run frontend linting and type
checking, Rust formatting, Clippy, compilation checks, and Rust tests. If a
frontend `test` script is added to `package.json`, the workflow runs it too.
The workflow then builds an unsigned Windows NSIS installer. Download the
`DocAlert-Windows-NSIS-*` artifact from the run's **Artifacts** section for
manual testing. New commits to the same pull request cancel outdated runs.
Merging a pull request does not publish a release.

## Reminders

While signed in with the home screen open, the app checks for documents expiring
today through the next 15 days. It checks on opening the screen and every hour,
and sends at most one desktop reminder per document per day. Reminders do not
run while the app is closed or signed out.

## Versioning

Use the version command to update the application version:

```sh
yarn version:bump patch
yarn version:bump minor
yarn version:bump major
yarn version:bump 2.0.0
```

The command reads the current version, requires a higher stable semantic
version, and updates `package.json`, `src-tauri/Cargo.toml`,
`src-tauri/tauri.conf.json`, and the DocAlert entry in `src-tauri/Cargo.lock`.
`yarn.lock` has no application version entry, so it does not change. Run
`yarn version:check` to check that the version fields agree. The command does
not commit, tag, or push changes.

## Signed releases

The updater checks the latest GitHub release in this repository,
`YogirajParmar/DocAlert-Rust-`, for `latest.json`. The public verification key
is configured in `src-tauri/tauri.conf.json`. The signing private key used for
releases must match it; keep that key secure and reuse it for future releases.
Electron update files cannot update a Tauri installation.

Set the repository Actions secret `TAURI_SIGNING_PRIVATE_KEY` to the private
key contents. If the key is password protected, also set
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The release workflow uses the default
`GITHUB_TOKEN` to publish to this repository. It does not code sign the Windows
installer.

To publish, run `yarn version:bump` with the desired increase or explicit
version, review and commit the changed files, and merge the change into `main`.
Then create and push the matching `v` tag (for example, `v0.2.0`) on that
commit. CI checks version consistency, and the release workflow rejects any
tag that differs from the application version or points outside `main`. It
runs the same checks as CI, then builds a signed Windows NSIS installer, generates
`latest.json`, and publishes the installer, its `.exe.sig`, and the manifest to
a GitHub Release. Only the release job reads the signing secrets. The workflow
does not code sign the Windows installer.

To test an end-to-end update, install an older signed release on Windows, then
publish a higher version with the same signing key. Confirm the new release has
the `.exe`, `.exe.sig`, and `latest.json` assets. Launch the older app, select
**Check for updates**, then **Download and install**. After it restarts, confirm
the displayed version matches the new release. The first signed release can be
installed as the baseline; an update requires a second, higher release.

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
