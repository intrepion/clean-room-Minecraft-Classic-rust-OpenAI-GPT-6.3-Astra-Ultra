import { test, expect } from './browser';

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

test('the movement pad turns a drag into travel and returns to center on release', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Settings' }).tap();
  await page.getByLabel('Show coordinates').check();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Play', exact: true }).tap();
  const coordinates = page.locator('#position');
  await expect(coordinates).toBeVisible();
  const start = await coordinates.innerText();
  const stick = page.getByRole('button', { name: 'Move', exact: true });
  const bounds = (await stick.boundingBox())!;
  const x = bounds.x + bounds.width / 2;
  await page.mouse.move(x, bounds.y + bounds.height / 2);
  await page.mouse.down();
  await page.mouse.move(x, bounds.y + 3);
  await expect(coordinates).not.toHaveText(start);
  await page.mouse.up();
  await expect(stick.locator('span')).toHaveCSS('transform', 'none');
  await page.getByRole('button', { name: 'Toggle flight' }).tap();
  await page.getByRole('button', { name: 'Jump or fly up' }).tap();
  await page.getByRole('button', { name: 'Fly down' }).tap();
  await expect(page.getByText('Flying', { exact: true })).toBeVisible();
});
