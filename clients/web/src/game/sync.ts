import { get } from './tools';

import { multiplayer, type Session } from './live';
import { setupVoice } from './voice';
import type { Game } from './renderer';

type Saved = { worldId: string; revision: string; forked?: boolean };
type Snapshot = Saved & { data: string };

function endpoint(value: string) {
  const url = new URL(value);
  const local = ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
  if (url.protocol !== 'https:' && !(url.protocol === 'http:' && local)) {
    throw new Error('Use HTTPS for remote servers.');
  }
  if (url.username || url.password || url.search || url.hash) {
    throw new Error('Use a server address without credentials, query or fragment.');
  }
  return url.href.replace(/\/$/, '');
}

function encode(bytes: Uint8Array) {
  let binary = '';
  for (let i = 0; i < bytes.length; i += 8192) {
    binary += String.fromCharCode(...bytes.subarray(i, i + 8192));
  }
  return btoa(binary);
}

// Credentials live only in this page. Revisions are specific to both the
// local save and remote world, so switching saves cannot reuse a stale base.
export function setupSync(game: Game, load: (data: Uint8Array, name: string) => void,
                          localId: () => string, tip: (message: string) => void) {
  const dialog = get<HTMLDialogElement>('sync');
  const login = get<HTMLFormElement>('sync-login');
  const input = (name: string) => get<HTMLInputElement>('sync-' + name);
  const world = input('id');
  const status = get<HTMLElement>('sync-status');
  const role = get<HTMLSelectElement>('sync-role');
  const revisions = new Map<string, string>();
  const key = (id: string) => localId() + '/' + id;
  let session: Session | undefined;
  let base = '';
  let pending: AbortController | undefined;

  async function rpc<T>(method: string, body: object): Promise<T> {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json', 'Connect-Protocol-Version': '1',
    };
    if (session) headers.Authorization = 'Bearer ' + session.token;
    const res = await fetch(base + '/windkiln.v1.Garden/' + method, {
      method: 'POST', cache: 'no-store', credentials: 'omit', redirect: 'error',
      referrerPolicy: 'no-referrer', headers, body: JSON.stringify(body),
      signal: pending ? AbortSignal.any([pending.signal, AbortSignal.timeout(15000)]) : AbortSignal.timeout(15000),
    });
    const response = await res.json();
    if (!res.ok) throw new Error(response.message || 'This server rejected the request.');
    return response as T;
  }

  const voice = setupVoice(() => rpc<{url: string; token: string}>('Voice', {worldId: world.value}));
  const live = multiplayer(game, load, tip, voice, (active, notice) => {
    world.readOnly = active;
    get('sync-upload').hidden = active || session?.role === 'visitor';
    get('sync-download').hidden = active;
    get('sync-join').hidden = active;
    get('sync-leave').hidden = !active;
    status.textContent = notice;
  });
  get('sync-join').onclick = () => {
    if (!world.reportValidity() || !session) return;
    void run(() => live.join(base, session!, world.value, pending!.signal));
  };
  get('sync-leave').onclick = () => live.leave();

  async function run(work: () => Promise<void>) {
    if (pending) return;
    pending = new AbortController();
    const fields = dialog.querySelectorAll<HTMLInputElement | HTMLButtonElement | HTMLSelectElement>(
      'input, button:not([data-close]), select');
    for (const field of fields) field.disabled = true;
    status.textContent = 'Connecting…';
    try { await work(); }
    catch (error) {
      status.textContent = pending.signal.aborted ? 'Transfer stopped.' :
        error instanceof TypeError ? 'Check the server address, connection and allowed web origin.' :
        error instanceof Error ? error.message : 'Transfer failed. Your local world is safe.';
    } finally {
      for (const field of fields) field.disabled = false;
      pending = undefined;
    }
  }

  dialog.addEventListener('close', () => {
    pending?.abort();
    input('ticket').value = '';
    input('code').value = '';
    input('code').hidden = true;
  });

  login.onsubmit = event => {
    event.preventDefault();
    void run(async () => {
      base = endpoint(input('address').value.trim());
      const result = await rpc<Session>('Claim', { invitation: input('ticket').value.trim(), label: 'Browser' });
      if (!result.token || !result.role || !result.deviceId) throw new Error('Invalid server response.');
      session = result;
      input('ticket').value = '';
      login.hidden = true;
      get('sync-online').hidden = false;
      get('sync-server').textContent = base + ' · ' + result.role;
      get('sync-upload').hidden = result.role === 'visitor';
      role.value = 'device';
      for (const option of role.options) {
        option.hidden = option.value !== 'device' && result.role !== 'owner' &&
          !(result.role === 'moderator' && option.value !== 'moderator');
      }
      status.textContent = 'Connected as ' + result.role + '.';
    });
  };
  get('sync-upload').onclick = () => {
    if (!world.reportValidity()) return;
    void run(async () => {
      const saved = await rpc<Saved>('Save', {
        worldId: world.value, baseRevision: revisions.get(key(world.value)) ?? '0', data: encode(game.save()),
      });
      world.value = saved.worldId;
      revisions.set(key(saved.worldId), saved.revision);
      status.textContent = (saved.forked ? 'Both versions kept. Your copy is ' : 'Uploaded ') +
        saved.worldId + ' · revision ' + saved.revision;
    });
  };
  get('sync-download').onclick = () => {
    if (!world.reportValidity()) return;
    void run(async () => {
      const result = await rpc<Snapshot>('Load', { worldId: world.value, revision: '0' });
      if (!result.data || result.data.length > 1_100_000 || result.worldId !== world.value) {
        throw new Error('Unexpected world data.');
      }
      if (!dialog.open) return;
      load(Uint8Array.from(atob(result.data), c => c.charCodeAt(0)), result.worldId + ' · v' + result.revision);
      revisions.set(key(world.value), result.revision);
      status.textContent = 'Opened revision ' + result.revision + ' as a new local copy.';
    });
  };
  get('sync-invite').onclick = () => void run(async () => {
    const result = await rpc<{ invitation: string }>('Invite', { role: role.value });
    const code = input('code');
    code.hidden = false;
    code.value = result.invitation;
    status.textContent = 'Share this code privately. It expires in 24 hours or when you disconnect.';
  });
  input('code').onclick = () => input('code').select();
  get('sync-disconnect').onclick = () => void run(async () => {
    await rpc('Revoke', { deviceId: session!.deviceId });
    live.disconnect();
    session = undefined;
    revisions.clear();
    login.hidden = false;
    get('sync-online').hidden = true;
    input('code').hidden = true;
    input('code').value = '';
    status.textContent = 'Disconnected. A new invitation is needed to reconnect.';
  });
  return {
    rpc, role: () => session?.role, live: () => !!live.currentWorld(),
    leave: live.leave, flush: live.flush, handleEdit: live.handleEdit,
  };
}
