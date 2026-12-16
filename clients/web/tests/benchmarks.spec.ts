import { expect, test } from '@playwright/test';

test('the six measured clients can be compared without reloading the page', async ({page}) => {
  await page.goto('./benchmarks/');
  await expect(page.getByRole('heading', {name:'Desktop results'})).toBeVisible();
  await expect(page.locator('#chart li')).toHaveCount(6);
  await expect(page.locator('#chart')).toContainText('24.41 MiB');
  await page.getByRole('combobox', { name: 'Measure', exact: true }).selectOption('packages');
  await expect(page.locator('#chart')).toContainText('354 packages');
  await expect(page.locator('#chart')).not.toContainText('MiB');
});
