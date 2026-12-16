import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import istanbul from 'istanbul-lib-coverage';
import { instrument } from './instrument.mjs';

const root = '.astro/coverage';
const read = path => JSON.parse(readFileSync(path, 'utf8'));

export function verify(actual, baseline, { allowNew = false } = {}) {
  const errors = [];
  if (!Object.keys(actual).length) errors.push('missing coverage');
  for (const path of Object.keys(baseline)) {
    if (!Object.hasOwn(actual, path)) errors.push(path + ' missing from coverage');
  }
  for (const [path, report] of Object.entries(actual)) {
    if (!Object.hasOwn(baseline, path)) {
      if (!allowNew) errors.push(path + ' missing baseline');
      continue;
    }
    for (const key of ['lines', 'branches']) {
      const [hit, total] = report[key] ?? [];
      const [min, all] = baseline[path][key] ?? [];
      if (![hit, total, min, all].every(n => Number.isSafeInteger(n) && n >= 0) ||
          hit > total || min > all || (!total && all) || hit * all < min * total) {
        errors.push(path + ' ' + key + ' ' + hit + '/' + total + ' below or incompatible with ' + min + '/' + all);
      }
    }
  }
  if (errors.length) throw new Error(errors.join('\n'));
}

function report() {
  const files = readdirSync(root + '/raw').filter(file => file.endsWith('.json'));
  if (!files.length) throw new Error('No browser coverage reports');
  const map = istanbul.createCoverageMap({});
  // Count even lazy modules that no page loaded. Their counters stay at zero.
  for (const file of readdirSync('src/game', { recursive: true }).sort()) {
    if (!file.endsWith('.ts') || file.endsWith('.d.ts')) continue;
    const path = 'src/game/' + file.replaceAll('\\', '/');
    map.addFileCoverage(instrument(readFileSync(path, 'utf8'), path).counters);
  }
  const stale = new Set();
  const measured = new Set();
  for (const file of files) {
    for (const [path, counters] of Object.entries(read(root + '/raw/' + file))) {
      const expected = map.fileCoverageFor(path);
      if (!['statementMap', 'branchMap', 'fnMap'].every(key => JSON.stringify(expected[key]) === JSON.stringify(counters[key]))) {
        stale.add(path);
        continue;
      }
      measured.add(path);
      map.merge({ [path]: counters });
    }
  }
  for (const path of stale) {
    if (!measured.has(path)) throw new Error('Source changed while testing ' + path);
    console.warn('Ignored counters from an earlier version of ' + path);
  }
  const summary = {};
  for (const path of map.files().sort()) {
    const { lines, branches } = map.fileCoverageFor(path).toSummary();
    summary[path] = { lines: [lines.covered, lines.total], branches: [branches.covered, branches.total] };
    console.log(path, 'lines', lines.covered + '/' + lines.total, 'branches', branches.covered + '/' + branches.total);
  }
  writeFileSync(root + '/coverage.json', JSON.stringify(map));
  writeFileSync(root + '/summary.json', JSON.stringify(summary, null, 2) + '\n');
  return summary;
}

if (import.meta.main) {
  const actual = report();
  const baseline = read('coverage/baseline.json');
  if (process.env.WK_COVERAGE_BASE) verify(baseline, read(process.env.WK_COVERAGE_BASE), { allowNew: true });
  verify(actual, baseline);
}
