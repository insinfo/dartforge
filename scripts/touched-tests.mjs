// touched-tests.mjs [--list] [BASE]: compiles, without running them, the tests of
// the crates that changed since BASE (HEAD^) and of every crate that depends on
// them. A short proof runs few tests; one that no longer compiles would only
// show in the long proof, where it stops all the tests of its crate.
//
// A crate also changes with a file outside it that it includes in its sources
// (`include_str!`, `include_bytes!`, `include!`, `#[path]`). The files of the
// whole workspace, such as Cargo.lock, touch every crate. --list only prints.
import { execFileSync, spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, posix, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

process.chdir(join(dirname(fileURLToPath(import.meta.url)), '..'));
const args = process.argv.slice(2);
const listOnly = args[0] === '--list';
if (listOnly) args.shift();
const output = (command, ...rest) =>
  execFileSync(command, rest, { encoding: 'utf8', maxBuffer: 1 << 28 });

/// The features that the long proof turns on (.github/workflows/proof.yml).
const FEATURES = {
  'dartforge-emit-native': ['embedded-llvm'],
  'dartforge-differential': ['embedded-llvm'],
  'dartforge-cli': ['native', 'jit'],
};
const WORKSPACE = /^(Cargo\.(toml|lock)|rust-toolchain(\.toml)?|\.cargo\/.*)$/;

const metadata = JSON.parse(output('cargo', 'metadata', '--no-deps', '--format-version', '1'));
const crates = metadata.packages.map((p) => ({
  name: p.name,
  directory: relative(metadata.workspace_root, dirname(p.manifest_path)).split(sep).join('/') + '/',
  uses: p.dependencies.filter((d) => d.path).map((d) => d.name),
}));
const owner = (file) => crates.find((c) => file.startsWith(c.directory))?.name;

const files = output('git', 'diff', '--name-only', '--no-renames', args[0] ?? 'HEAD^', 'HEAD')
  .split('\n').filter(Boolean);
const changed = new Set(files);
const touched = new Set(files.map(owner).filter(Boolean));
if (files.some((f) => WORKSPACE.test(f))) for (const c of crates) touched.add(c.name);

const INCLUDE =
  /(?:include(?:_str|_bytes)?!\(\s*|#\[path\s*=\s*)(concat!\(\s*env!\("CARGO_MANIFEST_DIR"\),\s*)?"([^"]+)"/g;
for (const source of output('git', 'ls-files', 'crates/*.rs').split('\n').filter(Boolean)) {
  const name = owner(source);
  if (!name || touched.has(name)) continue;
  const root = crates.find((c) => c.name === name).directory;
  for (const [, ofCrate, path] of readFileSync(source, 'utf8').matchAll(INCLUDE)) {
    if (changed.has(posix.join(ofCrate ? root : posix.dirname(source), path))) touched.add(name);
  }
}

const direct = [...touched];
// A Set visits what is added during the walk.
for (const name of touched) {
  for (const c of crates) if (c.uses.includes(name)) touched.add(c.name);
}
if (touched.size === 0) {
  console.log('no crate changed');
  process.exit(0);
}
const packages = [...touched].sort();
console.log(`changed: ${direct.sort().join(' ')}`);
console.log(`with their dependents: ${packages.join(' ')}`);
if (listOnly) process.exit(0);
const features = packages.flatMap((p) => (FEATURES[p] ?? []).map((f) => `${p}/${f}`));
const command = [
  'test', '--no-run', '--locked', '--release',
  ...packages.flatMap((p) => ['-p', p]),
  ...(features.length > 0 ? ['--features', features.join(',')] : []),
];
console.log(`cargo ${command.join(' ')}`);
process.exit(spawnSync('cargo', command, { stdio: 'inherit' }).status ?? 1);
