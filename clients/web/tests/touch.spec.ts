import { test, expect } from '@playwright/test';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

test('touch players can fly, choose a block and reach both edit actions', async ({ page }, info) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Play', exact: true }).tap();
  await page.getByRole('button', { name: 'Toggle flight' }).tap({ timeout: 15000 });
  await expect(page.getByText('Flying', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Browse blocks' }).tap();
  await page.getByRole('dialog').getByRole('button', { name: 'Glass', exact: true }).tap();
  await expect(page.getByRole('button', { name: 'Glass', pressed: true })).toBeVisible();
  for (const name of ['Remove block', 'Place block', 'Fly down', 'Jump or fly up']) {
    await expect(page.getByRole('button', { name })).toBeInViewport();
  }
  await info.attach('Touch HUD', { body: await page.screenshot(), contentType: 'image/png' });
});
