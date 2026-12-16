import { defineConfig } from '@playwright/test';

const coverage = !!process.env.WK_COVERAGE;
const port = coverage ? 4379 : 4331;
const host = 'http://127.0.0.1:' + port;
const baseURL = host + (process.env.BASE_PATH || '/').replace(/\/?$/, '/');
export default defineConfig({
  testDir: 'tests',
  snapshotPathTemplate: '{testDir}/{testFilePath}-snapshots/{arg}{ext}',
  workers: 1,
  ...(coverage ? { outputDir: '.astro/coverage/tests', testIgnore: ['voice.spec.ts'] } : {}),
  timeout: 90000,
  expect: { timeout: 15000 },
  use: {
    baseURL,
    viewport: { width: 1360, height: 850 },
    screenshot: 'only-on-failure',
    launchOptions: {
      executablePath: process.env.CHROMIUM_PATH,
      args: ['--enable-unsafe-swiftshader', ...(process.env.WEBGPU === '1'
        ? ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader']
        : ['--disable-features=WebGPU'])]
    }
  },
  webServer: {
    command: 'npm run preview -- --host 127.0.0.1 --port ' + port + ' --ignore-lock',
    url: baseURL, reuseExistingServer: !coverage && !process.env.CI,
  }
});
