import { readFileSync, writeFileSync } from 'node:fs';

const semverPattern = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const files = {
  package: 'package.json',
  cargo: 'src-tauri/Cargo.toml',
  tauri: 'src-tauri/tauri.conf.json',
  lock: 'src-tauri/Cargo.lock',
};

function parseVersion(version, source) {
  const match = semverPattern.exec(version);
  if (!match || match.slice(1).some((part) => !Number.isSafeInteger(Number(part)))) {
    throw new Error(`${source} has an invalid stable semantic version: ${version}`);
  }
  return match.slice(1).map(Number);
}

function replaceOne(content, pattern, replacement, source) {
  const matches = [...content.matchAll(pattern)];
  if (matches.length !== 1) {
    throw new Error(`Expected exactly one version entry in ${source}; found ${matches.length}`);
  }
  return content.replace(pattern, (_, before, after) => `${before}${replacement}${after}`);
}

function readVersions() {
  const contents = Object.fromEntries(
    Object.entries(files).map(([key, path]) => [key, readFileSync(path, 'utf8')]),
  );
  const packageVersion = JSON.parse(contents.package).version;
  const tauriVersion = JSON.parse(contents.tauri).version;
  const cargoPackage = /^\[package\]\s*\n([\s\S]*?)(?=^\[|$(?![\s\S]))/m.exec(contents.cargo);
  const lockPackage = /^\[\[package\]\]\s*\nname = "docalert"\s*\nversion = "([^"]+)"/gm;
  if (!cargoPackage) throw new Error('Missing [package] in src-tauri/Cargo.toml');
  const cargoVersion = /^version\s*=\s*"([^"]+)"\s*$/m.exec(cargoPackage[1])?.[1];
  const lockVersions = [...contents.lock.matchAll(lockPackage)];
  if (!cargoVersion || lockVersions.length !== 1) {
    throw new Error('Could not find a unique DocAlert version in Cargo.toml and Cargo.lock');
  }

  const versions = {
    [files.package]: packageVersion,
    [files.cargo]: cargoVersion,
    [files.tauri]: tauriVersion,
    [files.lock]: lockVersions[0][1],
  };
  for (const [path, version] of Object.entries(versions)) parseVersion(version, path);
  const current = packageVersion;
  if (Object.values(versions).some((version) => version !== current)) {
    throw new Error(`Application versions differ: ${JSON.stringify(versions)}`);
  }
  return { contents, current };
}

function main() {
  const args = process.argv.slice(2);
  if (args.length === 1 && args[0] === '--check') {
    const { current } = readVersions();
    console.log(`Application versions match: ${current}`);
    return;
  }
  if (args.length === 2 && args[0] === '--check-tag') {
    const { current } = readVersions();
    const tag = args[1];
    if (tag !== `v${current}`) {
      throw new Error(`Release tag ${tag} does not match application version v${current}`);
    }
    console.log(`Release tag matches application version: ${tag}`);
    return;
  }
  if (args.length !== 1 || args[0].startsWith('--')) {
    throw new Error('Usage: yarn version:bump <patch|minor|major|MAJOR.MINOR.PATCH>');
  }

  const { contents, current } = readVersions();
  const [major, minor, patch] = parseVersion(current, files.package);
  const target = {
    patch: () => `${major}.${minor}.${patch + 1}`,
    minor: () => `${major}.${minor + 1}.0`,
    major: () => `${major + 1}.0.0`,
  }[args[0]]?.() ?? args[0];
  const next = parseVersion(target, 'Requested version');
  const previous = [major, minor, patch];
  const increases = next.findIndex((part, index) => part !== previous[index]);
  if (increases === -1 || next[increases] < previous[increases]) {
    throw new Error(`New version ${target} must be greater than current version ${current}`);
  }

  const updated = {
    package: replaceOne(contents.package, /^(\s*"version"\s*:\s*")[^"]+("[,\s]*)$/gm,
      target, files.package),
    tauri: replaceOne(contents.tauri, /^(\s*"version"\s*:\s*")[^"]+("[,\s]*)$/gm,
      target, files.tauri),
    cargo: replaceOne(contents.cargo, /^(\[package\][\s\S]*?^version\s*=\s*")[^"]+("\s*)$/gm,
      target, files.cargo),
    lock: replaceOne(contents.lock, /^(\[\[package\]\]\s*\nname = "docalert"\s*\nversion = ")[^"]+("\s*)$/gm,
      target, files.lock),
  };
  for (const [key, path] of Object.entries(files)) writeFileSync(path, updated[key]);
  console.log(`Application version: ${current} -> ${target}`);
  console.log('Updated package.json, src-tauri/Cargo.toml, src-tauri/tauri.conf.json, and src-tauri/Cargo.lock.');
}

try {
  main();
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
