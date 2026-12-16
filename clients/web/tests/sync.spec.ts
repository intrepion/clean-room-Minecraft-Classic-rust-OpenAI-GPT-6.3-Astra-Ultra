import { expect, test } from '@playwright/test';
import { execFileSync, spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { once } from 'node:events';

test('manual sync requires a secure endpoint before sending an invitation', async ({ page }) => {
  await page.goto('./');
  await page.locator('#start').click();
  await page.keyboard.press('Escape');
  await page.locator('#open-sync').click({ timeout: 3000 });
  await page.getByLabel('Server address').fill('http://example.test');
  await page.getByLabel('One-time invitation').fill('a'.repeat(64));
  await page.getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(page.locator('#sync-status')).toContainText('HTTPS');
});

test('upload and restore with an isolated local Windkiln server', async ({ page, baseURL }) => {
  const bin = process.env.WINDKILN_SERVER_BIN;
  test.skip(!bin, 'Set WINDKILN_SERVER_BIN to exercise the Connect server');
  const folder = await mkdtemp(join(tmpdir(), 'windkiln-sync-'));
  const env = { ...process.env, WINDKILN_DB: join(folder, 'temp.db'),
    WINDKILN_BIND: '127.0.0.1:0', WINDKILN_ORIGIN: new URL(baseURL!).origin };
  const ticket = execFileSync(bin!, ['invite-owner'], { env, encoding: 'utf8' }).trim();
  const server = spawn(bin!, ['serve'], { env });
  try {
    const [message] = await once(server.stderr, 'data');
    const address = String(message).match(/127\.0\.0\.1:\d+/)![0];
    await page.goto('./');
    await page.locator('#start').click();
    await page.keyboard.press('Escape');
    await page.locator('#open-sync').click();
    await page.getByLabel('Server address').fill('http://' + address);
    await page.getByLabel('One-time invitation').fill(ticket);
    await page.getByRole('button', { name: 'Connect', exact: true }).click();
    await expect(page.locator('#sync-status')).toContainText('owner');
    await page.getByLabel('World ID').fill('pine');
    await page.getByRole('button', { name: 'Upload world' }).click();
    await expect(page.locator('#sync-status')).toContainText('revision 1');
    await page.getByRole('button', { name: 'Open a copy' }).click();
    await expect(page.locator('#sync')).toBeHidden();
    await expect(page.locator('#world-name')).toContainText('pine');
  } finally {
    server.kill();
    await once(server, 'exit');
    await rm(folder, { recursive: true });
  }
});
