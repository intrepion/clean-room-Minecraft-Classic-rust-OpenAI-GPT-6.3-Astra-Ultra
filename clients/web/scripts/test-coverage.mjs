import { mkdirSync, rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

if (!process.env.WINDKILN_SERVER_BIN) throw new Error('Set WINDKILN_SERVER_BIN to the local server executable');
if (!process.env.WINDKILN_TEST_LIVEKIT) throw new Error('Set WINDKILN_TEST_LIVEKIT to the local test relay executable');
const env = { ...process.env, WK_COVERAGE: '1', WEBGPU: '0' };
const run = (...args) => execFileSync(process.execPath, args, { env, stdio: 'inherit' });
run('--test', 'scripts/coverage.test.mjs');
rmSync('.astro/coverage', { recursive: true, force: true });
mkdirSync('.astro/coverage/raw', { recursive: true });
run(process.env.npm_execpath, 'run', 'build:site');
run(process.env.npm_execpath, 'run', 'test:e2e');
run('scripts/coverage.mjs');
