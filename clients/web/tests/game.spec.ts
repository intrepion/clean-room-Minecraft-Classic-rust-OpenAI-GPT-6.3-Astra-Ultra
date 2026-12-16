import { readFile } from "node:fs/promises";
import { test, expect } from './browser';

test('the title menu offers play, saves and keyboard help before entering the world', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Windkiln' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'My worlds' })).toBeVisible();
  await page.getByRole('button', { name: 'How to play' }).click();
  await expect(page.getByRole('dialog')).toContainText('Copper');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('sound and mouse preferences survive a reload', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Mute' }).click({ timeout: 15000 });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Look sensitivity').fill('145');
  await page.keyboard.press('Escape');
  await page.reload();
  await expect(page.getByRole('button', { name: 'Unmute' })).toBeVisible();
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Look sensitivity')).toHaveValue('145');
});

test('new worlds accept a name and a valid 32-bit seed', async ({ page }) => {
  await page.goto('./play/');
  await page.getByRole('button', { name: 'My worlds' }).click();
  await page.getByRole('button', { name: 'New world' }).click({ timeout: 15000 });
  await page.getByLabel('World name').fill('Coral garden');
  const seed = page.getByLabel('World seed');
  await seed.fill('4294967296');
  await page.getByRole('button', { name: 'Create world' }).click();
  await expect(seed).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog', { name: 'My worlds' })).toBeVisible();
});

test('the cached title and play routes open after disconnecting', async ({ page, context }) => {
  await page.goto('./');
  await expect(page.getByText('Offline ready')).toBeVisible({ timeout: 15000 });
  await context.setOffline(true);
  await page.goto('./play/');
  await page.getByRole('button', { name: 'How to play' }).click();
  await expect(page.getByRole('dialog')).toContainText('Copper');
});

test('the game links to accessible project notes and benchmark instructions', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('link', { name: 'About' }).click();
  for (const name of ['Architecture', 'Development', 'Testing', 'Changelog', 'Benchmarks']) {
    await page.getByRole('link', { name, exact: true }).click({ timeout: 15000 });
    await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
  }
  await page.getByRole('link', { name: 'Play', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Windkiln' })).toBeVisible();
});

test('a local world can be played, edited, paused and restored by name', async ({page}) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'My worlds' }).click();
  await page.getByRole('button', { name: 'New world' }).click();
  await page.getByLabel('World name').fill('Willow');
  await page.getByRole('button', { name: 'Create world' }).click();
  await expect(page.getByRole('button', { name: 'Pause' })).toBeVisible();
  await page.keyboard.press('1');
  await expect(page.getByRole('button', { name: 'Grass', pressed: true })).toBeVisible();
  await page.keyboard.press('f');
  await expect(page.getByText('Flying', { exact: true })).toBeVisible();
  await page.keyboard.press('b');
  await page.getByRole('button', { name: 'Brick', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Brick', pressed: true })).toBeVisible();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Save and quit' }).click();
  await page.reload();
  await page.getByRole('button', { name: 'My worlds' }).click();
  await page.getByRole('button', { name: /Willow/ }).first().click();
  await expect(page.getByRole('button', { name: 'Brick', pressed: true })).toBeVisible();
  await expect(page.getByText('Flying', { exact: true })).toBeVisible();
});

test('a 600 tick replay matches the native seed 42 world hash', async ({ page }) => {
  test.setTimeout(300000);
  await page.setViewportSize(process.env.WK_COVERAGE ? { width: 240, height: 150 } : { width: 480, height: 300 });
  await page.goto('./play/?replay=600');
  await expect(page.getByText('Replay', { exact: true })).toBeVisible();
  await expect(page.getByText('b9cdc4ad853cd39b', { exact: true })).toBeVisible({ timeout: 280000 });
});

test('players can back up a garden and import it as a separate copy', async ({ page }) => {
  await page.goto('./play/');
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.keyboard.press('Escape');
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export file' }).click({ timeout: 15000 });
  const backup = await download;
  expect(backup.suggestedFilename()).toBe('Garden Isles.wkiln');
  await page.getByRole('button', { name: 'Save and quit' }).click();
  await page.getByRole('button', { name: 'My worlds' }).click();
  const picker = page.waitForEvent('filechooser');
  await page.getByRole('button', { name: 'Import file' }).click();
  await (await picker).setFiles({ name: backup.suggestedFilename(), mimeType: 'application/octet-stream', buffer: await readFile(await backup.path()) });
  await expect(page.getByRole('button', { name: 'Pause' })).toBeVisible();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Save and quit' }).click();
  await page.getByRole('button', { name: 'My worlds' }).click();
  await expect(page.getByRole('button', { name: /Garden Isles/ })).toHaveCount(2);
});
