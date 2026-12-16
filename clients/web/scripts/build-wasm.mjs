import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { mkdirSync } from 'node:fs';

const target = 'wasm32-unknown-unknown';
const manifest = ['--manifest-path', '../../crates/browser/Cargo.toml', '--locked'];
const { target_directory } = JSON.parse(execFileSync('cargo', [
  'metadata', ...manifest, '--format-version=1', '--no-deps',
], { encoding: 'utf8' }));
execFileSync('cargo', ['build', ...manifest, '--target', target, '--release'], { stdio: 'inherit' });

const game = resolve('public/game');
mkdirSync(game, { recursive: true });
execFileSync(process.env.WASM_BINDGEN || 'wasm-bindgen', [
  join(target_directory, target, 'release', 'windkiln_browser.wasm'),
  '--target', 'web', '--out-dir', game
], { stdio: 'inherit' });
