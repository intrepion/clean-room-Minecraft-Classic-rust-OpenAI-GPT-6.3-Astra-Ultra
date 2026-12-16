import { test } from 'node:test';
import assert from 'node:assert/strict';
import { verify } from './coverage.mjs';

const file = (lines, branches = [0, 0]) => ({ 'src/game/a.ts': { lines, branches } });

test('compare exact fractions per file with no rounded percentages', () => {
  verify(file([4, 6]), file([2, 3]));
  assert.throws(() => verify(file([6666, 10000]), file([2, 3])), /lines/);
  assert.throws(() => verify(file([4, 4], [0, 2]), file([3, 4], [1, 2])), /branches/);
});

test('missing files, untracked modules, and missing counters fail', () => {
  assert.throws(() => verify({}, file([3, 4])), /missing/);
  assert.throws(() => verify(file([3, 4]), {}), /baseline/);
  assert.throws(() => verify(file([0, 0]), file([3, 4])), /lines/);
});

test('a new module can have its first reviewed baseline without lowering existing files', () => {
  const previous = file([3, 4]);
  const next = { ...previous, 'src/game/b.ts': { lines: [1, 2], branches: [0, 0] } };
  verify(next, previous, { allowNew: true });
  assert.throws(() => verify({ ...next, ...file([2, 4]) }, previous, { allowNew: true }), /lines/);
});
