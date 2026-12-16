import { test as base, type Page } from '@playwright/test';
import { randomUUID } from 'node:crypto';
import { writeFileSync } from 'node:fs';
export { expect } from '@playwright/test';

export async function observe(page: Page) {
  if (!process.env.WK_COVERAGE) return;
  await page.exposeFunction('reportCoverage', (data: object) => {
    writeFileSync('.astro/coverage/raw/' + randomUUID() + '.json', JSON.stringify(data));
  });
  await page.addInitScript(() => {
    window.addEventListener('pagehide', () => {
      if ('__coverage__' in window && 'reportCoverage' in window) {
        (window.reportCoverage as (v: unknown) => void)(window.__coverage__);
      }
    });
  });
}

export async function snapshot(page: Page) {
  if (!process.env.WK_COVERAGE || page.isClosed()) return;
  await page.evaluate(async () => {
    if ('__coverage__' in window && 'reportCoverage' in window) {
      await (window.reportCoverage as (v: unknown) => Promise<void>)(window.__coverage__);
    }
  });
}

export const test = base.extend({
  page: async ({ page }, use) => {
    await observe(page);
    await use(page);
    await snapshot(page);
  },
});
