import { test, expect } from './browser';
import { PNG } from 'pngjs';

test('the opening panorama contains sunlit greenery and warm terrain beyond the menu', async ({ page }, info) => {
  await page.goto('./');
  const { width, height } = page.viewportSize()!;
  await expect(async () => {
    const picture = await page.screenshot();
    const { data } = PNG.sync.read(picture);
    let grass = 0;
    let clay = 0;
    // Leave the HUD, logo, sky and buttons outside the sample.
    for (let y = Math.floor(height * .2); y < height * .9; y += 3) {
      for (let x = Math.floor(width * .53); x < width * .98; x += 3) {
        const i = (y * width + x) * 4;
        const r = data[i], g = data[i + 1], b = data[i + 2];
        if (g > r && g > b + 25) grass++;
        if (r > b + 30 && r > g + 15) clay++;
      }
    }
    expect(Math.min(grass, clay)).toBeGreaterThan(300);
    await info.attach('Title', { body: picture, contentType: 'image/png' });
  }).toPass({ timeout: 15000 });
});

test('the garden after 30 frames matches the approved view', async ({page}) => {
  await page.setViewportSize({width: 640, height: 400});
  await page.goto('./play/?replay=30');
  await expect(page.locator('#hash')).toHaveText('9900b4a538046b96', {timeout:45000});
  await page.addStyleTag({content: '#replay, .tools { display:none !important }'});
  await expect(page).toHaveScreenshot('garden.png', {
    threshold: 0.18, maxDiffPixelRatio: 0.015, animations:'disabled',
  });
});
