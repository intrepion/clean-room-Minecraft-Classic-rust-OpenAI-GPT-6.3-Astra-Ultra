import { readFileSync, writeFileSync } from 'node:fs';

const packages = ['@fontsource-variable/nunito', '@fontsource/lilita-one', '@lucide/astro', 'livekit-client'];
const licenses = packages.map(name => name + '\n\n' + readFileSync('node_modules/' + name + '/LICENSE', 'utf8'));
writeFileSync('public/notices.txt', licenses.join('\n\n'));
