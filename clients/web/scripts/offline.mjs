import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';

// Scope every URL to the installed worker. One build can serve at / or a Pages project path.
const files = readdirSync('dist', { recursive: true, withFileTypes: true })
  .filter(entry => entry.isFile() && !entry.name.endsWith('.d.ts') && entry.name !== 'sw.js')
  .map(entry => (entry.parentPath + '/' + entry.name).replaceAll('\\', '/').replace(/^dist\//, ''))
  .sort();
const hash = createHash('sha256');
for (const file of files) hash.update(file).update(readFileSync('dist/' + file));
const version = hash.digest('hex').slice(0, 16);
const paths = files.map(file => './' + file.replace(/index\.html$/, ''));
writeFileSync('dist/sw.js',
  'const assets = ' + JSON.stringify(paths) + ';\n' +
  'const version = ' + JSON.stringify(version) + ';\n' +
  readFileSync('scripts/service-worker.js', 'utf8')
);
