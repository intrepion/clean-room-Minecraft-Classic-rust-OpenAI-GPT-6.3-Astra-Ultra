import { get } from './tools';
import type { Game } from './renderer';
import type { setupVoice } from './voice';

export type Session = { token: string; deviceId: string; role: string };

type Update = {
  worldId: string; revision: string; deviceId: string; kind: string;
  data?: string; pose?: number[]; x?: number; y?: number; z?: number; block?: number; undoOf?: string;
};

export function multiplayer(game: Game, load: (data: Uint8Array, name: string) => void,
                            tip: (message: string) => void, voice: ReturnType<typeof setupVoice>,
                            state: (active: boolean, notice: string) => void) {
  const chip = get('live-state');
  const peers = new Map<string, number[]>();
  const undo: string[] = [];
  const redo: string[] = [];
  const pending = new Map<string, 'undo' | 'redo'>();
  let socket: WebSocket | undefined;
  // Keep only a verified, confirmed copy for this tab and session.
  // Offline edits after leaving must never enter a revision-only resume.
  let last: { world: string; revision: string; data: Uint8Array } | undefined;
  let world = '';
  let revision = '0';
  let visitor = false;
  let lastPosition = 0;

  function refresh() {
    const total = peers.size + 1;
    chip.textContent = (visitor ? 'Visiting' : 'Live') + ' · ' + total +
      (total === 1 ? ' player' : ' players') + ' · v' + revision;
  }

  function leave(message = 'Left live play. You can keep playing this copy offline.') {
    const old = socket;
    socket = undefined;
    old?.close();
    if (!world) return;
    last = {world, revision, data: game.save()};
    world = '';
    peers.clear();
    undo.length = redo.length = 0;
    pending.clear();
    chip.hidden = true;
    chip.textContent = '';
    game.multiplayer(false, false);
    voice.active(false);
    state(false, message);
    tip(message);
  }

  function apply(update: Update, me: string) {
    const { kind, deviceId, pose, undoOf } = update;
    if (kind === 'edit') {
      if (BigInt(update.revision) !== BigInt(revision) + 1n) throw new Error('Revision gap');
      const { x = 0, y = 0, z = 0, block = 0 } = update;
      if (![x,y,z].every(n => Number.isInteger(n) && n >= 0 && n < 64) ||
          !Number.isInteger(block) || block < 0 || block > 16) throw new Error('Invalid edit');
      game.change(x, y, z, block);
      revision = update.revision;
      if (deviceId === me) {
        if (!undoOf || undoOf === '0') {
          undo.push(revision);
          redo.length = 0;
        } else {
          (pending.get(undoOf) === 'undo' ? redo : undo).push(revision);
          pending.delete(undoOf);
        }
      }
      refresh();
    } else if (deviceId !== me && (kind === 'move' || kind === 'leave')) {
      const previous = peers.size;
      if (kind === 'leave') peers.delete(deviceId);
      else {
        if (!pose || pose.length !== 5 || !pose.every(Number.isFinite)) throw new Error('Invalid pose');
        peers.set(deviceId, pose.map(n => n / 4096));
        if (peers.size > 15) throw new Error('Invalid roster');
      }
      if (previous !== peers.size) refresh();
      game.peers(new Float32Array([...peers.values()].flat()));
    }
  }

  // ConnectRPC's JSON WebSocket framing keeps the bearer in metadata,
  // out of browser history, request URLs and reverse proxy access logs.
  function join(base: string, session: Session, id: string, signal: AbortSignal) {
    return new Promise<void>((resolve, reject) => {
      const cached = last?.world === id ? last : undefined;
      const url = new URL(base + '/windkiln.v1.Garden/Play');
      url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
      const ws = new WebSocket(url, 'connectrpc.1+json');
      socket = ws;
      const abort = () => stop('Join cancelled.');
      const timer = window.setTimeout(() => stop('The server did not respond.'), 15000);

      function settled() {
        clearTimeout(timer);
        signal.removeEventListener('abort', abort);
      }

      function stop(reason: string) {
        if (socket !== ws) return;
        settled();
        if (!world) reject(new Error(reason));
        leave(reason + ' Rejoin to resume sharing.');
      }

      signal.addEventListener('abort', abort, { once: true });
      ws.onclose = () => stop('Live connection closed.');
      ws.onerror = () => stop('Cannot reach live play on this server.');
      ws.onopen = () => {
        ws.send('M' + JSON.stringify([['authorization', 'Bearer ' + session.token]]));
        ws.send('B' + JSON.stringify({ worldId: id, revision: cached?.revision ?? '0' }));
      };
      ws.onmessage = event => {
        if (socket !== ws || typeof event.data !== 'string') return;
        const payload = event.data;
        try {
          if (payload.startsWith('M')) return;
          if (payload.startsWith('S')) {
            const status = JSON.parse(payload.slice(1) || '{}');
            stop(status.error?.message || 'Live session ended.');
            return;
          }
          if (!payload.startsWith('B') || payload.length > 1_200_000) throw new Error();
          const update: Update = JSON.parse(payload.slice(1));
          if (update.worldId !== id || !update.deviceId) throw new Error();
          if (world) {
            apply(update, session.deviceId);
            return;
          }
          if (update.kind !== 'join' || update.deviceId !== session.deviceId ||
              BigInt(update.revision) < 1n || (update.data?.length ?? 0) > 1_100_000) throw new Error();
          const data = update.data ? Uint8Array.from(atob(update.data), c => c.charCodeAt(0)) :
            cached?.revision === update.revision ? cached.data : undefined;
          if (!data) throw new Error();
          settled();
          load(data, id + ' · live');
          world = id;
          revision = update.revision;
          visitor = session.role === 'visitor';
          game.multiplayer(true, visitor);
          // A resumed copy can have a different hotbar selection than
          // the host's original save. Reassert it before any edits.
          if (!update.data) game.select(game.selected());
          voice.active(true);
          state(true, 'Playing live in ' + id + '.');
          chip.hidden = false;
          refresh();
          tip(visitor ? 'Visiting ' + id + ' · view only' : 'Sharing edits in ' + id);
          resolve();
        } catch {
          stop('Unexpected live data.');
        }
      };
    });
  }

  function flush() {
    if (!world || socket?.readyState !== WebSocket.OPEN) return;
    if (socket.bufferedAmount > 131072) {
      leave('Connection too slow. Rejoin to resume sharing.');
      return;
    }
    const frames = game.inputs();
    for (let i = 0; i < frames.length; i += 8) {
      const frame = btoa(String.fromCharCode(...frames.subarray(i, i + 7)));
      socket.send('B' + JSON.stringify({ frame, selected: frames[i + 7] }));
    }
    const now = performance.now();
    if (now - lastPosition >= 100) {
      voice.positions(peers, [...game.position()]);
      lastPosition = now;
    }
  }

  function handleEdit(type: 'undo' | 'redo' | 'place' | 'remove') {
    if (!world) return false;
    if (visitor) {
      tip('Visitors can look around. Ask the host for a builder invitation to edit.');
      return true;
    }
    if (type !== 'undo' && type !== 'redo') return false;
    const undoRevision = (type === 'undo' ? undo : redo).pop();
    if (undoRevision && socket?.readyState === WebSocket.OPEN) {
      flush();
      pending.set(undoRevision, type);
      socket?.send('B' + JSON.stringify({ undoRevision }));
    } else tip('Nothing to ' + type);
    return true;
  }

  function disconnect() {
    leave();
    last = undefined;
  }

  return { join, leave, disconnect, flush, handleEdit, currentWorld: () => world };
}
