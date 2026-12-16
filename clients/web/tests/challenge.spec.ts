import { serverAddress } from './server';
import { expect, test } from './browser';
import { execFileSync, spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { once } from 'node:events';

test('a failed mill run keeps the original garden and offers no score upload', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.keyboard.press('3');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Mill challenge' }).click();
  await page.getByRole('button', { name: 'Start run' }).click();
  await expect(page.getByText('One copper block', { exact: true })).toBeVisible();
  await page.mouse.click(680, 425, { button: 'right' });
  await expect(page.getByText('The lamps stayed dark. Try again.')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Submit replay' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Resume' }).press('Enter');
  await expect(page.getByRole('button', { name: 'Stone', pressed: true })).toBeVisible();
});

test('complete a mill run with the keyboard and explicitly submit to a local server', async ({ page, baseURL }) => {
  const bin = process.env.WINDKILN_SERVER_BIN;
  test.skip(!bin, 'Set WINDKILN_SERVER_BIN to verify challenge submissions');
  const folder = await mkdtemp(join(tmpdir(), 'windkiln-race-'));
  const env = { ...process.env, WINDKILN_DB: join(folder, 'temp.db'),
    WINDKILN_BIND: '127.0.0.1:0', WINDKILN_ORIGIN: new URL(baseURL!).origin };
  const ticket = execFileSync(bin!, ['invite-owner'], { env, encoding: 'utf8' }).trim();
  const server = spawn(bin!, ['serve'], { env });
  try {
    const address = await serverAddress(server);
    await page.setViewportSize({ width: 720, height: 480 });
    await page.clock.install({ time: new Date('2025-06-01T12:00:00Z') });
    await page.goto('./');
    await page.locator('#start').click();
    await page.keyboard.press('Escape');
    await page.locator('#open-sync').click();
    await page.getByLabel('Server address').fill('http://' + address);
    await page.getByLabel('One-time invitation').fill(ticket);
    await page.getByRole('button', { name: 'Connect', exact: true }).click();
    await expect(page.locator('#sync-status')).toContainText('owner');
    await page.keyboard.press('Escape');
    await page.getByRole('button', { name: 'Mill challenge' }).click();
    await page.getByRole('button', { name: 'Leaderboard' }).click();
    await expect(page.getByText('No verified times yet.')).toBeVisible();
    await page.clock.pauseAt(new Date('2025-06-01T12:02:00Z'));
    await page.clock.fastForward(100);
    await page.getByRole('button', { name: 'Start run' }).click();

    // Advance the browser clock in batches below the simulation's 120 ms cap.
    const hold = async (key: string, ms: number) => {
      await page.keyboard.down(key);
      for (; ms > 0;) {
        const step = Math.ceil(ms / Math.ceil(ms / 100));
        await page.clock.fastForward(step);
        ms -= step;
      }
      await page.keyboard.up(key);
    };
    await hold('w', 4085);
    await hold('d', 634);
    await hold('ArrowRight', 410);
    await hold('ArrowDown', 201);
    await page.mouse.down({ button: 'right' });
    await page.mouse.up({ button: 'right' });
    await page.clock.fastForward(100);
    await page.clock.resume();
    await expect(page.getByText(/Three lamps lit in/)).toBeVisible();
    await page.getByRole('button', { name: 'Leaderboard' }).click();
    await expect(page.getByText('No verified times yet.')).toBeVisible();
    await page.getByRole('button', { name: 'Submit replay' }).click();
    await expect(page.getByText('Replay verified.')).toBeVisible();
    await page.getByRole('button', { name: 'Leaderboard' }).click();
    await expect(page.getByRole('list', { name: 'Group leaderboard' }).getByRole('listitem')).toHaveCount(1);
    await expect(page.getByText(/Group best .*Your best/)).toBeVisible();
  } finally {
    server.kill();
    if (server.exitCode === null && server.signalCode === null) await once(server, 'exit');
    await rm(folder, { recursive: true });
  }
});
