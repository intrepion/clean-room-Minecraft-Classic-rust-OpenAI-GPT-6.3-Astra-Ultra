import { defineConfig } from 'astro/config';

export default defineConfig({
  site: 'https://intrepion.github.io',
  base: process.env.BASE_PATH || '/',
  trailingSlash: 'always',
  devToolbar: { enabled: false }
});
