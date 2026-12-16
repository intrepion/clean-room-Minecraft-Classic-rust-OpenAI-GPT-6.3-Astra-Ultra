import {test, expect, observe, snapshot} from './browser';
import { serverAddress } from './server';
import {execFileSync, spawn} from 'node:child_process';
import {mkdtemp, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {randomBytes} from 'node:crypto';
import {once} from 'node:events';

// The test accepts only a local executable and launches its own room and fake mics.
test.use({launchOptions: {
  executablePath: process.env.CHROMIUM_PATH,
  args: ['--enable-unsafe-swiftshader', '--disable-features=WebGPU',
         '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'],
}});

test('private room exchanges encrypted microphone tracks and stops on leave', async ({browser,baseURL}) => {
  test.setTimeout(150000);
  const bin = process.env.WINDKILN_SERVER_BIN;
  const relay = process.env.WINDKILN_TEST_LIVEKIT;
  test.skip(!bin || !relay, 'Requires local Windkiln and LiveKit test executables');
  const folder = await mkdtemp(join(tmpdir(), 'windkiln-voice-'));
  const secret = randomBytes(32).toString('hex');
  const host = '127.0.0.1';
  const sfu = spawn(relay!, ['--bind',host,'--node-ip',host], {
    env:{PATH:process.env.PATH, LIVEKIT_CONFIG: JSON.stringify({
      port: 17930, rtc:{udp_port:17931, tcp_port:17932, enable_loopback_candidate:true},
      keys:{local:secret},
    })},
  });
  const env = {...process.env, WINDKILN_DB:join(folder,'test.db'),
    WINDKILN_LIVEKIT_URL:'ws://127.0.0.1:17930', WINDKILN_LIVEKIT_KEY:'local',
    WINDKILN_LIVEKIT_SECRET:secret, WINDKILN_ORIGIN:new URL(baseURL!).origin,
    WINDKILN_BIND:'127.0.0.1:0'};
  const tickets = [0,1].map(() => execFileSync(bin!, ['invite-owner'],{env,encoding:'utf8'}).trim());
  const server = spawn(bin!, ['serve'], {env});
  try {
    const address = await serverAddress(server);
    const key = randomBytes(32).toString('hex');
    const players = [await browser.newPage(), await browser.newPage()];
    for (const [i,page] of players.entries()) {
      await page.setViewportSize({width:900, height:680});
      page.setDefaultTimeout(25000);
      await observe(page);
      await page.bringToFront();
      // A sustained test tone is audible long enough to trigger the relay's
      // active speaker threshold. Keep real devices completely out of this test.
      await page.addInitScript(() => {
        navigator.mediaDevices.getUserMedia = async () => {
          const ac = new AudioContext();
          const sink = ac.createMediaStreamDestination();
          const tone = ac.createOscillator();
          tone.frequency.value = 440;
          tone.connect(sink);
          tone.start();
          await ac.resume();
          // The listener tab may be in the background by the time the
          // remote track arrives. Reuse its already active fixture context.
          Object.assign(window, { fixtureAudio: ac });
          return sink.stream;
        };
      });
      await page.goto(baseURL!);
      await page.locator('#start').click();
      await page.keyboard.press('Escape');
      await page.locator('#open-sync').click();
      await page.locator('#sync-address').fill('http://'+address);
      await page.locator('#sync-ticket').fill(tickets[i]);
      await page.getByRole('button', { name:'Connect', exact:true }).click();
      if (!i) {
        await page.locator('#sync-upload').click();
        await expect(page.locator('#sync-status')).toContainText('revision 1');
      }
      await page.locator('#sync-join').click();
      await expect(page.locator('#live-state')).toContainText('v1');
      await page.keyboard.press('Escape');
      await page.locator('#open-voice').click();
      await page.locator('#voice-key').fill(key);
      await page.locator('#voice-form button.key').click();
      await expect(page.locator('#voice-status')).toContainText('Encrypted');
      await page.locator('#voice [data-close]').click();
      await page.locator('#resume').click();
    }
    for (const page of players) await expect(page.locator('#listeners input')).toHaveCount(1);
    const heard = await players[0].evaluateHandle(() => {
      const stream = document.querySelector('audio')!.srcObject as MediaStream;
      const ac = (window as typeof window & { fixtureAudio: AudioContext }).fixtureAudio;
      const analyser = ac.createAnalyser();
      ac.createMediaStreamSource(stream).connect(analyser);
      return analyser;
    });
    const level = () => heard.evaluate(node => {
      const signal = new Float32Array(node.fftSize);
      node.getFloatTimeDomainData(signal);
      return Math.max(...signal);
    });
    expect(await level()).toBeLessThan(.01);
    await players[1].keyboard.down('v');
    await expect(players[1].locator('#talk')).toHaveAttribute('aria-pressed','true');
    await expect.poll(level).toBeGreaterThan(.05);
    await expect(players[0].locator('#speaking')).toBeVisible();
    await players[1].keyboard.up('v');
    await expect(players[1].locator('#talk')).toHaveAttribute('aria-pressed','false');
    await expect.poll(level).toBeLessThan(.01);
    await players[1].keyboard.press('Escape');
    await players[1].locator('#open-voice').click();
    await players[1].locator('#voice-leave').click();
    await expect(players[0].locator('#listeners input')).toHaveCount(0);
    for (const page of players) {
      await snapshot(page);
      await page.close();
    }
  } finally {
    for (const process of [server, sfu]) {
      if (process.exitCode === null && process.signalCode === null) {
        process.kill();
        await once(process,'exit');
      }
    }
    await rm(folder,{recursive:true});
  }
});
