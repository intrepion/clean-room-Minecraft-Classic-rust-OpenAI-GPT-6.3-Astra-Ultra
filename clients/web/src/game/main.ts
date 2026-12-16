import { session } from './session';
import { get, tools } from './tools';
import { initialize, type Game } from './renderer';

function replay(game: Game, ticks: number) {
  get('title').hidden = true;
  get('replay').hidden = false;
  const progress = get('progress');
  let tick = 0;
  return () => {
    game.replay(tick++);
    progress.textContent = tick + ' / ' + ticks;
    if (tick === ticks) get('hash').textContent = game.hash();
    return tick < ticks;
  };
}

function showError(message: unknown) {
  console.error(message);
  get('error').hidden = false;
  get('start').disabled = true;
  get('renderer').textContent = 'Renderer unavailable · ' + String(message);
}

export function setup() {
  tools();
  get('shuffle').onclick = () => {
    get<HTMLInputElement>('seed').value = String(crypto.getRandomValues(new Uint32Array(1))[0]);
  };
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-open]')) {
    button.onclick = () => {
      const dialog = get<HTMLDialogElement>(button.dataset.open!);
      dialog.showModal();
    };
  }
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-close]')) {
    button.onclick = () => button.closest('dialog')?.close();
  }
  if (import.meta.env.PROD && 'serviceWorker' in navigator) {
    navigator.serviceWorker.register(import.meta.env.BASE_URL + 'sw.js')
      .then(() => navigator.serviceWorker.ready)
      .then(() => { get('offline').hidden = false; })
      .catch(error => console.warn('Offline play unavailable', error));
  }

  initialize().then(game => {
    const ticks = Number(new URLSearchParams(location.search).get('replay'));
    const frame: (now: number) => boolean | void = Number.isSafeInteger(ticks) && ticks > 0 && ticks <= 1000000
      ? replay(game, ticks) : session(game);
    function draw(now: number) {
      try {
        if (game.lost()) throw new Error('Graphics device lost');
        if (frame(now) !== false) requestAnimationFrame(draw);
      } catch (error) { showError(error); }
    }
    requestAnimationFrame(draw);
  }).catch(showError);
}
