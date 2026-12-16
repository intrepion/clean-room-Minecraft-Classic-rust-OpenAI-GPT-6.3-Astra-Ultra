import type { ChildProcessWithoutNullStreams } from 'node:child_process';
import { createInterface } from 'node:readline';

// stderr can deliver part of the listener address in a single data event.
export async function serverAddress(server: ChildProcessWithoutNullStreams) {
  const lines = createInterface({ input: server.stderr });
  for await (const line of lines) {
    const match = line.match(/^Windkiln listening on (127\.0\.0\.1:\d+)$/);
    if (match) return match[1];
  }
  throw new Error('The local Windkiln server exited before opening a listener');
}
