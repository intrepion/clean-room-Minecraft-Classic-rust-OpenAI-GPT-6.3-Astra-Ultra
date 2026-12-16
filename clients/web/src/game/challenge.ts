import type { Game } from './renderer';
import type { setupSync } from './sync';
import { get, chime } from './tools';

type Times = { personalBest?: number; groupBest?: number; top?: number[] };
const seconds = (ticks: number) => (ticks / 60).toFixed(2) + ' s';

export function setupChallenge(game: Game, sync: ReturnType<typeof setupSync>, input: { stop(): void }) {
  const pause = get<HTMLDialogElement>('paused');
  const dialog = get<HTMLDialogElement>('challenge');
  const start = get('run-start');
  const submit = get('run-submit');
  const board = get('run-board');
  const time = get('run-clock');
  const result = get('run-result');
  const status = get('run-status');
  const ranks = get('run-ranks');
  let running = false;
  let replay: Uint8Array | undefined;

  function refresh() {
    const live = sync.live();
    start.disabled = live;
    board.hidden = !sync.role();
    submit.hidden = board.hidden || !replay;
    get('run-help').textContent = live ? 'Leave live play in World sync to start a solo run.' :
      'Your garden stays as you left it. Pause to end a run.';
    get('scores-info').textContent = board.hidden ?
      'Connect in World sync to share a replay or see group times.' :
      replay ? 'Submit sends the recorded controls to your server for verification.' : '';
    status.textContent = '';
    ranks.replaceChildren();
  }
  get('open-challenge').addEventListener('click', refresh);

  start.onclick = () => {
    if (running || sync.live() || !game.challengeStart()) return;
    running = true;
    replay = undefined;
    time.hidden = false;
    time.textContent = seconds(3600);
    get('belt').hidden = get('note').hidden = get('remove').hidden = true;
    get('lit').textContent = 'One copper block';
    dialog.close();
    pause.close();
  };

  function stop() {
    const ticks = game.challengeTicks();
    const done = game.challengeDone();
    const frames = game.challengeEnd();
    running = false;
    time.hidden = true;
    get('belt').hidden = get('remove').hidden = false;
    get('lit').textContent = '';
    pause.showModal();
    input.stop();
    if (frames.length) {
      replay = frames;
      result.textContent = 'Three lamps lit in ' + seconds(ticks) + '.';
      [523, 659, 784].forEach((pitch, i) => chime(pitch, i * .1));
    } else {
      result.textContent = !done ? 'Run ended. Your garden is ready.' :
        ticks === 3600 ? 'Time’s up. Try again.' : 'The lamps stayed dark. Try again.';
    }
    refresh();
    dialog.showModal();
  }

  async function scores(upload: boolean) {
    if (!sync.role() || (upload && !replay)) return;
    submit.disabled = board.disabled = start.disabled = true;
    ranks.replaceChildren();
    status.textContent = upload ? 'Verifying replay…' : 'Checking times…';
    const request = { challenge: 'mill-v1' };
    try {
      const times = upload ? await sync.rpc<Times>('Submit', {
        ...request, frames: btoa(String.fromCharCode(...replay!)),
      }) : await sync.rpc<Times>('Leaderboard', request);
      if (upload) {
        replay = undefined;
        submit.hidden = true;
        get('scores-info').textContent = 'Replay verified.';
      }
      status.textContent = times.groupBest ?
        'Group best ' + seconds(times.groupBest) +
          (times.personalBest ? ' · Your best ' + seconds(times.personalBest) : '') :
        'No verified times yet.';
      for (const ticks of times.top?.slice(0, 10) ?? []) {
        const row = document.createElement('li');
        row.textContent = seconds(ticks);
        ranks.append(row);
      }
    } catch (error) {
      status.textContent = error instanceof Error ? error.message : 'Unable to reach the server.';
    } finally {
      submit.disabled = board.disabled = false;
      start.disabled = sync.live();
    }
  }

  submit.onclick = () => void scores(true);
  board.onclick = () => void scores(false);
  return {
    running: () => running, stop,
    update() {
      time.textContent = seconds(3600 - game.challengeTicks());
      if (game.challengeDone()) stop();
    },
  };
}
