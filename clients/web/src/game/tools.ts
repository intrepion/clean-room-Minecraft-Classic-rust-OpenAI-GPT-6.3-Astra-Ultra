export const get = <T extends HTMLElement = HTMLButtonElement>(id: string) =>
  document.getElementById(id) as T;

const key = 'windkiln:preferences:v1';
export const preferences = {
  sensitivity: 100,
  invert: false,
  effects: true,
  coordinates: false,
  touch: 'auto',
};

let context: AudioContext | undefined;

// A pitched wooden strike with two short, inharmonic resonances.
export function chime(hz = 420, delay = 0) {
  if (!preferences.effects || !window.AudioContext) return;
  context ??= new AudioContext();
  if (context.state === 'suspended') void context.resume();
  const start = context.currentTime + delay;
  for (const [ratio, strength, duration] of [[1, .085, .48], [2.72, .033, .13], [4.17, .018, .06]]) {
    const oscillator = context.createOscillator();
    oscillator.frequency.value = hz * ratio;
    const gain = context.createGain();
    gain.gain.setValueAtTime(.0001, start);
    gain.gain.exponentialRampToValueAtTime(strength, start + .006);
    gain.gain.exponentialRampToValueAtTime(.0001, start + duration);
    oscillator.connect(gain).connect(context.destination);
    oscillator.start(start);
    oscillator.stop(start + duration);
  }
}

export const isTouch = () => preferences.touch === 'on' ||
  (preferences.touch === 'auto' && matchMedia('(pointer: coarse)').matches);

export function tools() {
  const input = (id: string) => get<HTMLInputElement>(id);
  const sound = get('sound');
  const fullscreen = get('fullscreen');
  const touch = get<HTMLSelectElement>('touch');
  const checks = ['invert', 'effects', 'coordinates'] as const;

  try { Object.assign(preferences, JSON.parse(localStorage.getItem(key) || '{}')); }
  catch { /* Settings remain usable when browser storage is disabled. */ }

  function refresh() {
    input('sensitivity').value = String(preferences.sensitivity);
    get('percent').textContent = input('sensitivity').value + '%';
    touch.value = preferences.touch;
    for (const id of checks) input(id).checked = preferences[id];
    sound.ariaLabel = sound.title = preferences.effects ? 'Mute' : 'Unmute';
    document.body.classList.toggle('touch', isTouch());
  }

  function store() {
    refresh();
    try { localStorage.setItem(key, JSON.stringify(preferences)); }
    catch { /* Private browsing may reject writes. */ }
  }

  refresh();
  matchMedia('(pointer: coarse)').addEventListener('change', refresh);
  get('settings').oninput = () => {
    preferences.sensitivity = input('sensitivity').valueAsNumber;
    preferences.touch = touch.value;
    for (const id of checks) preferences[id] = input(id).checked;
    store();
  };
  sound.onclick = () => {
    preferences.effects = !preferences.effects;
    store();
    chime(560);
  };
  fullscreen.hidden = !document.fullscreenEnabled;
  fullscreen.onclick = async () => {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await document.documentElement.requestFullscreen();
  };
  document.onfullscreenchange = () => {
    fullscreen.ariaLabel = fullscreen.title = document.fullscreenElement ? 'Exit fullscreen' : 'Fullscreen';
  };
  document.addEventListener('click', event => {
    const button = (event.target as Element).closest('button');
    if (button && button !== sound && !button.hasAttribute('data-action')) chime();
  });
}
