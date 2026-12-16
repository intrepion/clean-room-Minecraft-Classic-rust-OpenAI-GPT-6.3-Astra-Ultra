import { relative } from 'node:path';
import istanbul from 'istanbul-lib-instrument';

export function instrument(source, path) {
  const writer = istanbul.createInstrumenter({
    esModules: true, parserPlugins: ['typescript'], compact: false,
  });
  const code = writer.instrumentSync(source, path);
  return { code, counters: writer.lastFileCoverage() };
}

// Count the original TypeScript before Astro strips types and bundles modules.
export const coveragePlugin = {
  name: 'windkiln-coverage',
  enforce: 'pre',
  transform(source, id) {
    const path = relative(process.cwd(), id).replaceAll('\\', '/');
    if (path.startsWith('src/game/') && path.endsWith('.ts')) {
      return { code: instrument(source, path).code, map: null };
    }
  },
};
