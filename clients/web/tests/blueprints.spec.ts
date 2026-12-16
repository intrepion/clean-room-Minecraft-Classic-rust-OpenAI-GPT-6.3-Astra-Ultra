import { test, expect } from './browser';

test('offline blueprints copy a box, turn it, paste and undo an entire batch', async ({ page }) => {
  await page.goto('./');
  await page.locator('#start').click();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Blueprints', exact: true }).click();
  const panel = page.getByRole('dialog', { name: 'Blueprints' });
  const status = panel.getByRole('status');
  const button = (name: string) => panel.getByRole('button', { name, exact: true });
  const row = async (name: string, point: number[]) => {
    for (const [n, axis] of ['X', 'Y', 'Z'].entries()) {
      await panel.getByLabel(name + ' ' + axis, { exact: true }).fill(String(point[n]));
    }
  };
  await expect(button('Paste')).toBeDisabled();
  await expect(button('Undo blueprint')).toBeDisabled();
  await button('Set Corner A from view').click();
  await panel.getByLabel('Corner B Y').fill('64');
  await button('Copy').click();
  await expect(panel.getByLabel('Corner B Y')).toBeFocused();
  await row('Corner A', [4, 54, 4]);
  await row('Corner B', [5, 54, 6]);
  await panel.getByLabel('Fill material').selectOption({ label: 'Brick' });
  await button('Fill').click();
  await expect(status).toContainText('6 blocks');
  await button('Copy').click();
  await expect(panel.locator('#stamp-size')).toContainText('2 × 1 × 3');
  await button('Rotate 90°').click();
  await expect(panel.locator('#stamp-size')).toContainText('3 × 1 × 2');
  await row('Destination', [63, 54, 11]);
  await button('Paste').click();
  await expect(status).toContainText('inside the garden');
  await row('Destination', [10, 54, 11]);
  await button('Paste').click();
  await expect(status).toContainText('6 blocks');
  await button('Paste').click();
  await expect(status).toContainText('No blocks');
  await button('Undo blueprint').click();
  await expect(status).toContainText('6 blocks');
  await button('Undo blueprint').click();
  await expect(button('Undo blueprint')).toBeDisabled();
  await row('Corner B', [63, 63, 63]);
  await button('Copy').click();
  await expect(status).toContainText('4,096');
  await page.setViewportSize({ width: 375, height: 640 });
  await expect(panel).toBeVisible();
  expect(await panel.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBeTruthy();
  await button('Close').click();
  await expect(page.locator('#paused')).toBeVisible();
});

test('the WASM bridge rejects offline building in a challenge and a shared garden', async ({ page }) => {
  await page.goto('./');
  await expect(page.locator('#start')).toBeEnabled();
  const result = await page.evaluate(async () => {
    const url = new URL('game/windkiln_browser.js', location.href);
    const wasm: typeof import('../public/game/windkiln_browser') = await import(url.href);
    await wasm.default();
    const game = await wasm.createGl(document.createElement('canvas'), 42);
    function denied() {
      const before = game.hash();
      try {
        game.blueprint('fill', [0, 55, 0, 1, 55, 2], 3);
      } catch (error) {
        return game.hash() === before && String(error).includes('offline');
      }
      return false;
    }
    game.blueprint('copy', [0, 55, 0, 1, 55, 2], 0);
    const started = game.challengeStart();
    const challenge = denied();
    game.challengeEnd();
    const clipboard = [...game.blueprintState()].slice(0, 3);
    game.multiplayer(true, false);
    const live = denied();
    game.multiplayer(false, false);
    const changed = game.blueprint('fill', [0, 55, 0, 1, 55, 2], 3);
    const saved = game.save();
    const hash = game.hash();
    game.reset(1);
    game.load(saved);
    const restored = game.hash() === hash && !game.blueprintState()[3];
    game.free();
    return { started, challenge, live, changed, restored, clipboard };
  });
  expect(result).toEqual({
    started: true,
    challenge: true,
    live: true,
    changed: 6,
    restored: true,
    clipboard: [2, 1, 3],
  });
});
