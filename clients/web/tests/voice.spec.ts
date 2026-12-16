import { expect, test } from '@playwright/test';
import { gain, privateKey } from '../src/game/voice';

test('proximity mutes distant and unavailable peers and respects volume', () => {
  expect(gain([0,0,0],[0,0,0],.5,true)).toBe(.5);
  expect(gain([0,0,0],[0,0,100],1,true)).toBe(0);
  expect(gain([0,0,0],undefined,1,true)).toBe(0);
  expect(gain([0,0,0],[0,0,100],.4,false)).toBe(.4);
  expect(gain([0,0,0],[0,0,1],0,false)).toBe(0);
});

test('private voice rejects short shared phrases and malformed keys', () => {
  expect(privateKey('windkiln')).toBe(false);
  expect(privateKey('x'.repeat(64))).toBe(false);
  expect(privateKey('af'.repeat(32))).toBe(true);
});
