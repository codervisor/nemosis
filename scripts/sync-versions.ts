/**
 * sync-versions.ts — Propagate root package.json version to all workspace packages and Cargo.toml.
 *
 * Usage:
 *   pnpm tsx scripts/sync-versions.ts
 *   pnpm tsx scripts/sync-versions.ts --version 0.2.16-dev.12345678
 */

import { readFileSync, writeFileSync, existsSync } from 'fs';
import { join, resolve } from 'path';
import { globSync } from 'glob';

const ROOT = resolve(__dirname, '..');
const rootPkgPath = join(ROOT, 'package.json');
const cargoPath = join(ROOT, 'Cargo.toml');
const workspaceGlobs = ['packages/*/package.json'];

function main() {
  const rootPkg = JSON.parse(readFileSync(rootPkgPath, 'utf8'));

  const versionOverride = process.argv.find((a) => a.startsWith('--version='))?.split('=')[1]
    ?? (process.argv.includes('--version') ? process.argv[process.argv.indexOf('--version') + 1] : undefined);

  const version = versionOverride ?? rootPkg.version;
  console.log(`📦 Syncing version: ${version}`);

  let updated = 0;
  let skipped = 0;
  let errors = 0;

  for (const pattern of workspaceGlobs) {
    const matches = globSync(join(ROOT, pattern));
    for (const pkgPath of matches) {
      try {
        const pkg = JSON.parse(readFileSync(pkgPath, 'utf8'));
        if (pkg.version === version) {
          console.log(`  ⏭️  ${pkg.name}: already at ${version}`);
          skipped++;
          continue;
        }
        pkg.version = version;
        writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n');
        console.log(`  ✅ ${pkg.name}: → ${version}`);
        updated++;
      } catch (err) {
        console.error(`  ❌ ${pkgPath}: ${err}`);
        errors++;
      }
    }
  }

  if (existsSync(cargoPath)) {
    try {
      const cargo = readFileSync(cargoPath, 'utf8');
      const cargoVersion = version.replace(/-.*$/, '');
      const updatedCargo = cargo.replace(
        /^version\s*=\s*"[^"]*"/m,
        `version = "${cargoVersion}"`
      );
      if (cargo !== updatedCargo) {
        writeFileSync(cargoPath, updatedCargo);
        console.log(`  ✅ Cargo.toml: → ${cargoVersion}`);
        updated++;
      } else {
        console.log(`  ⏭️  Cargo.toml: already at ${cargoVersion}`);
        skipped++;
      }
    } catch (err) {
      console.error(`  ❌ Cargo.toml: ${err}`);
      errors++;
    }
  }

  console.log(`\n📊 Updated: ${updated}, Skipped: ${skipped}, Errors: ${errors}`);
  if (errors > 0) process.exit(1);
}

main();
