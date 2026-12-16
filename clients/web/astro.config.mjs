import { defineConfig } from 'astro/config';

const coverage = !!process.env.WK_COVERAGE;
export default defineConfig({
  ...(coverage ? {
    outDir: './.astro/coverage/site',
    vite: { plugins: [(await import('./scripts/instrument.mjs')).coveragePlugin] },
  } : {}),
  site: 'https://intrepion.github.io',
  base: process.env.BASE_PATH || '/',
  trailingSlash: 'always',
  devToolbar: { enabled: false }
});
