import type { Commands } from './controls';
import { get } from './tools';
import type { Game } from './renderer';

export function touch(game: Game, commands: Commands) {
  const stick = get('stick');
  const handle = stick.querySelector('span')!;
  const axes = { right: 0, forward: 0, up: 0 };
  const center = () => {
    handle.style.transform = '';
    axes.right = 0;
    axes.forward = 0;
  };
  const drag = (event: PointerEvent) => {
    if (!stick.hasPointerCapture(event.pointerId)) return;
    const area = stick.getBoundingClientRect();
    const dx = event.clientX - area.left - area.width / 2;
    const dy = event.clientY - area.top - area.height / 2;
    const max = area.width * .3;
    const r = Math.max(max, Math.hypot(dx, dy));
    axes.right = dx / r;
    axes.forward = -dy / r;
    handle.style.transform = 'translate(' + dx * max / r + 'px, ' + dy * max / r + 'px)';
  };
  stick.onpointerdown = event => { stick.setPointerCapture(event.pointerId); drag(event); };
  stick.onpointermove = drag;
  stick.onlostpointercapture = center;

  for (const direction of ['ascend', 'descend']) {
    const button = get(direction);
    button.onpointerdown = event => {
      button.setPointerCapture(event.pointerId);
      axes.up = direction === 'ascend' ? 1 : -1;
    };
    button.onlostpointercapture = () => { axes.up = 0; };
  }
  get('fly').onclick = () => game.fly();
  get('remove').onclick = () => commands.edit('remove');
  get('place').onclick = () => commands.edit('place');
  return {
    axes,
    stop: () => { center(); axes.up = 0; },
    refresh: () => {
      get('descend').hidden = !game.flying();
      get('fly').ariaPressed = String(game.flying());
    },
  };
}
