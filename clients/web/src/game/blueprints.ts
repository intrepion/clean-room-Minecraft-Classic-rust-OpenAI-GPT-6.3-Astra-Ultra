import { get } from './tools';
import type { Game } from './renderer';

export function setupBlueprints(game: Game, available: () => boolean, save: () => Promise<boolean>) {
  const panel = get<HTMLDialogElement>('blueprints');
  const opener = get('open-blueprints');
  const status = get<HTMLElement>('plan-message');
  const material = get<HTMLSelectElement>('fill-block');
  const rows = [0, 1, 2].map((i) => [
    ...panel.querySelectorAll<HTMLInputElement>('[data-point="' + i + '"]'),
  ]);
  const point = (row: number) => rows[row].map((input) => input.valueAsNumber);
  const align = (row: number) => {
    const aim = game.blueprintAim();
    rows[row].forEach((input, i) => (input.valueAsNumber = aim[i]));
  };
  function selection() {
    const a = point(0),
      b = point(1);
    const count = a.reduce((volume, n, i) => volume * (Math.abs(n - b[i]) + 1), 1);
    get('box-size').textContent = Number.isInteger(count)
      ? count + (count === 1 ? ' block' : ' blocks')
      : 'Check corners';
  }
  function update() {
    const [x, y, z, canUndo] = game.blueprintState();
    get('stamp-size').textContent = x ? [x, y, z].join(' × ') : 'Empty';
    get('plan-rotate').disabled = get('plan-paste').disabled = !x;
    get('plan-undo').disabled = !canUndo;
  }
  function gate() {
    opener.hidden = !available();
  }
  get('paused').addEventListener('toggle', gate);
  get('sync').addEventListener('close', gate);
  panel.oninput = selection;
  for (const button of panel.querySelectorAll<HTMLButtonElement>('[data-aim]')) {
    button.onclick = () => {
      align(Number(button.dataset.aim));
      selection();
    };
  }
  opener.onclick = () => {
    if (!available()) return;
    if (!rows[0][0].value) {
      rows.forEach((_, i) => align(i));
      material.value = String(game.selected());
    }
    selection();
    update();
    status.textContent = '';
    panel.showModal();
  };
  for (const action of ['fill', 'copy', 'rotate', 'paste', 'undo']) {
    get('plan-' + action).onclick = () => {
      if (!available()) return;
      const fields =
        action === 'paste' ? rows[2] : action === 'copy' || action === 'fill' ? rows[0].concat(rows[1]) : [];
      if (fields.some((input) => !input.reportValidity())) return;
      try {
        const count = game.blueprint(
          action,
          fields.map((i) => i.valueAsNumber),
          Number(material.value)
        );
        status.removeAttribute('data-error');
        if (count) {
          status.textContent =
            (action === 'undo' ? 'Restored ' : 'Changed ') + count + (count === 1 ? ' block.' : ' blocks.');
          void save();
        } else {
          status.textContent = action === 'copy' ? 'Copied the selection.' : 'Turned clockwise 90°.';
        }
        update();
      } catch (error) {
        status.setAttribute('data-error', '');
        status.textContent = String(error);
      }
    };
  }
  return () => {
    rows[0][0].value = '';
  };
}
