import { get } from './tools';

export function gain(me: number[], peer: number[] | undefined, volume: number, near: boolean) {
  if (!near) return volume;
  if (!peer) return 0;
  const distance = Math.hypot(me[0]-peer[0], me[1]-peer[1], me[2]-peer[2]);
  return Number.isFinite(distance) ? volume * Math.max(0,1-distance/24) : 0;
}

export function privateKey(key: string) {
  return /^[a-f0-9]{64}$/.test(key);
}

export type Grant = {url: string, token: string};
export type Speaker = { volume: (gain: number) => void, remove: () => void };
export type Link = { talk: (held: boolean) => void, stop: () => void };

export function setupVoice(request: () => Promise<Grant>) {
  const input = (name: string) => get<HTMLInputElement>(name);
  const form = get<HTMLFormElement>('voice-form');
  const status = get('voice-status');
  const key = input('voice-key');
  const talk = get('talk');
  const speaking = get('speaking');
  const speakers = new Map<string, {speaker: Speaker, slider: HTMLInputElement}>();
  let peers = new Map<string, number[]>();
  let local: number[] = [];
  let link: Link | undefined;
  let attempt: AbortController | undefined;

  function mix() {
    for (const [id, {speaker, slider}] of speakers) {
      const volume = input('deafen').checked ? 0 : slider.valueAsNumber;
      speaker.volume(gain(local, peers.get(id), volume, input('nearby').checked));
    }
  }

  function output(id: string, speaker?: Speaker) {
    const old = speakers.get(id);
    old?.speaker.remove();
    old?.slider.parentElement?.remove();
    speakers.delete(id);
    if (!speaker) return;
    const slider = document.createElement('input');
    Object.assign(slider, {type: 'range', min: '0', max: '1', step: '.05', value: '1'});
    const label = document.createElement('label');
    label.append('Player ' + id, slider);
    get('listeners').append(label);
    speakers.set(id, {slider, speaker});
    mix();
  }

  function press(held: boolean) {
    if (held && (!link || document.hidden || document.querySelector('dialog[open]'))) return;
    link?.talk(held);
    talk.ariaPressed = String(held);
    talk.textContent = held ? 'Speaking' : 'Hold V to talk';
  }

  function leave(message = '') {
    press(false);
    attempt?.abort();
    attempt = undefined;
    link = undefined;
    for (const id of speakers.keys()) output(id);
    key.value = '';
    form.hidden = false;
    get('voice-controls').hidden = talk.hidden = speaking.hidden = true;
    status.textContent = message;
  }

  get('voice-generate').onclick = () => {
    key.value = [...crypto.getRandomValues(new Uint8Array(32))]
      .map(value => value.toString(16).padStart(2, '0')).join('');
    key.select();
  };
  form.onsubmit = async event => {
    event.preventDefault();
    if (get('open-voice').hidden || !privateKey(key.value) || attempt) return;
    const secret = key.value;
    key.value = '';
    form.hidden = true;
    get('voice-controls').hidden = false;
    status.textContent = 'Connecting securely…';
    attempt = new AbortController();
    const {signal} = attempt;
    const failed = () => {
      if (!signal.aborted) leave('Private voice unavailable. Check voice hosting, browser support, microphone access and the shared key.');
    };
    try {
      const grant = await request();
      if (signal.aborted) return;
      const {connect} = await import('./private-room');
      if (signal.aborted) return;
      const connection = await connect(grant, secret, signal, output, ids => {
        speaking.hidden = ids.length === 0;
        speaking.textContent = 'Speaking · ' + ids.join(', ');
      }, failed);
      if (signal.aborted) return;
      link = connection;
      talk.hidden = false;
      status.textContent = 'Encrypted · Hold V during play to speak.';
    } catch { failed(); }
  };
  get('voice-controls').oninput = mix;
  get('voice-leave').onclick = () => leave();
  talk.onpointerdown = event => {
    talk.setPointerCapture(event.pointerId);
    press(true);
  };
  talk.onlostpointercapture = talk.onpointercancel = talk.onpointerup = () => press(false);
  window.addEventListener('keydown', e => {
    if (e.code === 'KeyV' && !e.repeat && !e.ctrlKey && !e.metaKey && !e.altKey) press(true);
  });
  window.addEventListener('keyup', e => { if (e.code === 'KeyV') press(false); });
  window.addEventListener('blur', () => press(false));
  document.addEventListener('visibilitychange', () => press(false));
  window.addEventListener('pagehide', () => leave());
  for (const dialog of document.querySelectorAll('dialog')) {
    new MutationObserver(() => { if (dialog.open) press(false); }).observe(dialog, {attributes:true, attributeFilter:['open']});
  }
  return {
    active(online: boolean) {
      get('open-voice').hidden = !online;
      if (!online) {
        leave();
        get<HTMLDialogElement>('voice').close();
      }
    },
    positions(players: Map<string, number[]>, me: number[]) {
      peers = players;
      local = me;
      mix();
    },
  };
}
