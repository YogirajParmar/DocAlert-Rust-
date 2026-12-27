# Releasing DocAlert

These commands use a Bash or zsh terminal. Run them from the repository root.
For example, a patch bump from `0.1.0` creates `v0.1.1`.

## Before starting

- Confirm the intended changes are merged into `main` and the working tree is
  clean. A release tag must point to a commit on `main`.
- Confirm the repository's Actions secret `TAURI_SIGNING_PRIVATE_KEY` contains
  the Tauri updater private key matching the public key in
  `src-tauri/tauri.conf.json`. If that private key has a password, also set
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Reuse the same key so installed versions
  can verify updates. Keep the private key out of Git.
- Make sure the previous release's Windows installer is available if you want
  to test updating an installed copy.

## 1. Bump the application version

```sh
git fetch origin --tags
git switch main
git pull --ff-only origin main
git status --short
yarn install --frozen-lockfile
yarn version:bump patch
RELEASE_VERSION=$(node -p "require('./package.json').version")
yarn version:check
git diff --check
git diff -- package.json src-tauri/Cargo.toml src-tauri/tauri.conf.json src-tauri/Cargo.lock
```

Use `minor`, `major`, or an explicit version such as `0.2.0` instead of `patch`
when appropriate. The bump command updates the four versioned files shown in
the final `git diff`; it does not create a commit or tag. If the starting
version is `0.1.0`, `patch` sets `RELEASE_VERSION` to `0.1.1`.

## 2. Review and merge the version bump

```sh
git switch -c "release/v${RELEASE_VERSION}"
git add package.json src-tauri/Cargo.toml src-tauri/tauri.conf.json src-tauri/Cargo.lock
git commit -m "Bump DocAlert to v${RELEASE_VERSION}"
git push -u origin "release/v${RELEASE_VERSION}"
```

Open a pull request from this branch into `main`. Wait for **Checks** to pass.
The pull request produces an unsigned Windows NSIS installer as a
`DocAlert-Windows-NSIS-*` Actions artifact; install it on a Windows test machine
and check the changes included in this release. This artifact is for testing,
not the signed updater release. Merge the pull request after review.

## 3. Tag the merged commit

```sh
git switch main
git pull --ff-only origin main
git fetch origin --tags
RELEASE_VERSION=$(node -p "require('./package.json').version")
yarn version:check
node scripts/version.mjs --check-tag "v${RELEASE_VERSION}"
git tag --list "v${RELEASE_VERSION}"
git tag -a "v${RELEASE_VERSION}" -m "DocAlert v${RELEASE_VERSION}"
git push origin "v${RELEASE_VERSION}"
```

Check that `git tag --list` prints nothing before creating the tag. Tag the
merged `main` commit, not the release branch commit. Pushing the tag starts the
**Release DocAlert** workflow; merging the pull request alone does not publish
a release. Do not move or force-push an existing release tag.

## 4. Check the published release

Wait for the **Release DocAlert** GitHub Actions workflow to finish. It checks
that the tag matches the application version and belongs to `main`, runs the
repository checks, builds a Windows NSIS installer, signs the Tauri updater
artifact, generates `latest.json`, and publishes the GitHub Release.

Confirm the release has one Windows `.exe` installer, its `.exe.sig` file, and
`latest.json`. Check that the manifest version is the version in the tag.
Install the release on Windows and check the application version and changed
features. To verify updating, open an older **signed** DocAlert release on
Windows, select **Check for updates**, then **Download and install**. After the
restart, check that it reports the new version. The Windows installer is signed
for Tauri updates, but the executable itself is not Windows code signed.

If the workflow fails, inspect the failed job and fix the cause before trying
again. Rerun a failed workflow for a transient error. If the tagged source needs
changes, make a new version bump and tag rather than moving a published tag.
