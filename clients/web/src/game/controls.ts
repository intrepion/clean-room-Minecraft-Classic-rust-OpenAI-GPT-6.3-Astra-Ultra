import { touch } from "./touch";
import { get, isTouch, preferences } from './tools';
import type { Game } from './renderer';

export type Commands = {
  active: () => boolean;
  pause: () => void;
  select: (index: number) => void;
  pick: (id: number) => void;
  inventory: () => void;
  edit: (command: 'remove' | 'place' | 'undo' | 'redo') => void;
  tip: (text: string) => void;
};

export function controls(game: Game, commands: Commands) {
  const canvas = get<HTMLCanvasElement>('world');
  const keys = new Set<string>();
  const pad = touch(game, commands);
  let locked = false;
  function lock() {
    if (isTouch() || !canvas.requestPointerLock || document.pointerLockElement) return;
    canvas.requestPointerLock()?.catch(() => commands.tip('Drag to look around'));
  }
  function stop() {
    keys.clear();
    pad.stop();
    game.move(0, 0, 0, false, false);
    if (document.pointerLockElement) document.exitPointerLock();
  }
  function turn(dx: number, dy: number) {
    const scale = preferences.sensitivity * .000024;
    game.look(dx * scale, dy * scale * (preferences.invert ? 1 : -1));
  }

  document.addEventListener('pointerlockchange', () => {
    const was = locked;
    locked = document.pointerLockElement === canvas;
    // Permission can arrive after stop() opened a menu or left the world.
    if (locked && !commands.active()) document.exitPointerLock();
    if (was && !locked && commands.active()) commands.pause();
  });
  document.addEventListener('mousemove', event => {
    if (commands.active() && locked) turn(event.movementX, event.movementY);
  });
  canvas.oncontextmenu = event => event.preventDefault();
  canvas.onpointerdown = event => {
    if (!commands.active() || event.pointerType === 'touch') return;
    if (!locked) lock();
    if (event.button === 1) commands.pick(game.target());
    if (event.button === 0 || event.button === 2) commands.edit(event.button === 2 ? 'place' : 'remove');
  };
  canvas.onpointermove = event => {
    if (commands.active() && !locked && event.buttons) turn(event.movementX, event.movementY);
  };
  window.addEventListener('wheel', event => {
    if (!commands.active()) return;
    const slots = [...get('hotbar').children];
    const index = slots.findIndex(button => button.ariaPressed === 'true');
    commands.select((index + Math.sign(event.deltaY) + slots.length) % slots.length);
  });

  window.addEventListener('keydown', event => {
    if (!commands.active() || event.altKey || event.metaKey || event.ctrlKey) return;
    const code = event.code;
    if (/^(Digit[1-9]|Arrow.*|Key[WASDFBRZY]|Shift.*|Space|Escape)$/.test(code)) {
      event.preventDefault();
    }
    if (event.repeat) return;
    keys.add(code);
    if (/^Digit[1-9]$/.test(code)) commands.select(Number(code.slice(-1)) - 1);
    if (code === 'Escape') commands.pause();
    if (code === 'KeyF') game.fly();
    if (code === 'KeyB') commands.inventory();
    if (code === 'KeyR') game.respawn();
    if (code === 'KeyZ') commands.edit('undo');
    if (code === 'KeyY') commands.edit('redo');
  });
  window.addEventListener('keyup', e => keys.delete(e.code));
  window.addEventListener('blur', () => {
    if (commands.active()) commands.pause();
  });

  function update(dt: number) {
    const axis = (a: string, b: string) => Number(keys.has(a)) - Number(keys.has(b));
    const fast = keys.has('ShiftLeft') || keys.has('ShiftRight');
    const jump = keys.has('Space');
    const { right, forward, up } = pad.axes;
    game.move(forward + axis("KeyW", "KeyS"), right + axis("KeyD", "KeyA"), fast ? -1 : up, jump, fast);
    if (isTouch()) pad.refresh();
    const turnSpeed = dt * 1.7;
    game.look(axis('ArrowRight', 'ArrowLeft') * turnSpeed, axis('ArrowUp', 'ArrowDown') * turnSpeed);
  }
  return { update, lock, stop };
}
