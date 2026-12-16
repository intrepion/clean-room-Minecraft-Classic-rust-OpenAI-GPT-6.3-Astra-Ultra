import { test, expect } from './browser';

test('pausing releases pointer capture even when the request completes late', async ({ page }) => {
  await page.addInitScript(() => {
    let owner: HTMLElement | null = null;
    Object.defineProperty(document, 'pointerLockElement', { get: () => owner });
    HTMLElement.prototype.requestPointerLock = function () {
      return new Promise<void>(resolve => {
        window.addEventListener('grantPointer', () => {
          owner = this;
          document.dispatchEvent(new Event('pointerlockchange'));
          resolve();
        }, { once:true });
      });
    };
    document.exitPointerLock = () => {
      owner = null;
      document.dispatchEvent(new Event('pointerlockchange'));
    };
  });
  await page.goto('./');
  await page.locator('#start').click();
  await page.keyboard.press('Escape');
  await expect(page.locator('#paused')).toBeVisible();
  const capture = await page.evaluate(() => {
    window.dispatchEvent(new Event('grantPointer'));
    return document.pointerLockElement?.id ?? null;
  });
  expect(capture).toBeNull();
  await page.getByRole('button', {name:'Resume'}).click();
  await expect(page.locator('#paused')).not.toBeVisible();
});

test('players can drag to look and wrap the hotbar when pointer lock is unavailable', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(HTMLElement.prototype, 'requestPointerLock', {value:undefined});
  });
  await page.goto('./');
  await page.locator('#start').click();
  await page.mouse.move(620,400);
  await page.mouse.down();
  await page.mouse.move(630,410);
  await page.mouse.up();
  await page.mouse.wheel(0,120);
  await expect(page.getByRole('button',{name:'Grass',pressed:true})).toBeVisible();
  await page.mouse.wheel(0,-120);
  await expect(page.getByRole('button',{name:'Copper',pressed:true})).toBeVisible();
  await page.keyboard.press('r');
  await page.keyboard.press('z');
  await expect(page.locator('#note')).toHaveText('Nothing to undo');
  await page.keyboard.press('y');
  await expect(page.locator('#note')).toHaveText('Nothing to redo');
  await page.keyboard.press('Escape');
  await page.mouse.wheel(0,120);
  await page.getByRole('button',{name:'Resume'}).click();
  await expect(page.getByRole('button',{name:'Copper',pressed:true})).toBeVisible();
});
