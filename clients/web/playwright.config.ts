import { defineConfig } from '@playwright/test';

const host = 'http://127.0.0.1:4331';
const baseURL = host + (process.env.BASE_PATH || '/').replace(/\/?$/, '/');
export default defineConfig({
  testDir: 'tests',
  workers: 1,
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
    command: 'npm run preview -- --host 127.0.0.1 --port 4331 --ignore-lock',
    url: baseURL, reuseExistingServer: !process.env.CI,
  }
});
