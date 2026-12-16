import { serverAddress } from './server';
import { expect, test, observe, snapshot } from './browser';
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
    const address = await serverAddress(server);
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
    if (server.exitCode === null && server.signalCode === null) await once(server, 'exit');
    await rm(folder, { recursive: true });
  }
});

test('two invited browsers join the same world and share a block edit', async ({ browser, page, baseURL }) => {
  const bin = process.env.WINDKILN_SERVER_BIN;
  test.skip(!bin, 'Set WINDKILN_SERVER_BIN for the live multiplayer fixture');
  const folder = await mkdtemp(join(tmpdir(), 'windkiln-play-'));
  const env = { ...process.env, WINDKILN_DB: join(folder, 'temp.db'),
    WINDKILN_BIND: '127.0.0.1:0', WINDKILN_ORIGIN: new URL(baseURL!).origin };
  const ticket = execFileSync(bin!, ['invite-owner'], { env, encoding: 'utf8' }).trim();
  const server = spawn(bin!, ['serve'], { env });
  const second = await browser.newPage({viewport: {width: 900, height: 640}});
  await observe(second);
  await page.setViewportSize({width: 900, height: 640});
  // Wait for the real simulation to rotate down, independent of GPU speed.
  let pitch = 0;
  const bases: string[] = [];
  second.on('websocket', socket => socket.on('framesent', ({ payload }) => {
    if (typeof payload !== 'string' || !payload.startsWith('B')) return;
    const { frame, worldId, revision } = JSON.parse(payload.slice(1));
    if (worldId) bases.push(revision);
    if (frame) pitch += Buffer.from(frame, 'base64').readInt16LE(4);
  }));
  try {
    const address = await serverAddress(server);
    const login = async (client: typeof page, code: string) => {
      await client.goto(baseURL!);
      await client.locator('#start').click();
      await client.keyboard.press('Escape');
      await client.locator('#open-sync').click();
      await client.getByLabel('Server address').fill('http://' + address);
      await client.getByLabel('One-time invitation').fill(code);
      await client.getByRole('button', { name: 'Connect', exact: true }).click();
      await expect(client.locator('#sync-status')).toContainText('Connected');
    };
    await login(page, ticket);
    await page.getByRole('button', { name: 'Upload world' }).click();
    await expect(page.locator('#sync-status')).toContainText('revision 1');
    await page.locator('#sync-invites summary').click();
    await page.locator('#sync-role').selectOption('builder');
    await page.locator('#sync-invite').click();
    await expect(page.locator('#sync-code')).toBeVisible();
    await login(second, await page.locator('#sync-code').inputValue());
    for (const client of [page, second]) {
      await client.bringToFront();
      await client.getByRole('button', { name: 'Join live' }).click({ timeout: 3500 });
      await expect(client.locator('#live-state')).toContainText('v1');
    }
    await expect(second.locator('#live-state')).toContainText('2 players', {timeout:10000});
    await second.mouse.move(640, 320);
    await second.keyboard.down('ArrowDown');
    await expect.poll(() => pitch).toBeLessThan(-4200);
    await second.keyboard.up('ArrowDown');
    await second.mouse.down();
    await second.mouse.up();
    for (const client of [page, second]) await expect(client.locator('#live-state')).toContainText('v2');
    await second.keyboard.press('z');
    for (const client of [page, second]) await expect(client.locator('#live-state')).toContainText('v3');
    await second.keyboard.press('y');
    for (const client of [page, second]) await expect(client.locator('#live-state')).toContainText('v4');
    await second.keyboard.press('Escape');
    await second.locator('#open-voice').click();
    await second.locator('#voice-generate').click();
    await second.getByRole('button', {name:'Join encrypted voice'}).click();
    await expect(second.locator('#voice-status')).toContainText('Private voice unavailable');
    await expect(second.locator('#voice-key')).toHaveValue('');
    await expect(second.locator('#talk')).toBeHidden();
    await second.locator('#voice [data-close]').click();
    await second.locator('#open-sync').click();
    await second.getByRole('button', {name:'Leave live'}).click();
    await expect(second.locator('#live-state')).toBeHidden();
    await expect(second.locator('#open-voice')).toBeHidden();
    await expect(page.locator('#live-state')).toContainText('1 player');
    await second.getByRole('button', { name: 'Join live' }).click();
    await expect(second.locator('#live-state')).toContainText('v4');
    expect(bases).toEqual(['0', '4']);
  } finally {
    await snapshot(second);
    await second.close();
    server.kill();
    if (server.exitCode === null && server.signalCode === null) await once(server, 'exit');
    await rm(folder, {recursive: true});
  }
});
