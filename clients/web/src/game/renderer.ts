import { get } from './tools';
import type { Game } from '../../public/game/windkiln_browser';

export type { Game };

function dimensions() {
  const ratio = Math.min(devicePixelRatio || 1, 2, 3840 / innerWidth, 2160 / innerHeight);
  return [Math.max(1, Math.round(innerWidth * ratio)), Math.max(1, Math.round(innerHeight * ratio))] as const;
}

// A browser can advertise a WebGPU adapter and immediately lose the device.
// The title scene always has a bright sky. Read back only its first frame.
function hasSky(canvas: HTMLCanvasElement) {
  const probe = document.createElement('canvas');
  probe.width = probe.height = 1;
  const ctx = probe.getContext('2d');
  if (!ctx) return true;
  ctx.drawImage(canvas, Math.floor(canvas.width / 2), 1, 1, 1, 0, 0, 1, 1);
  const [red, green, blue] = ctx.getImageData(0, 0, 1, 1).data;
  return red + green + blue > 15;
}

export async function initialize() {
  const url = import.meta.env.BASE_URL + 'game/windkiln_browser.js';
  const wasm: typeof import('../../public/game/windkiln_browser') = await import(/* @vite-ignore */ url);
  await wasm.default();
  const canvas = get<HTMLCanvasElement>('world');
  [canvas.width, canvas.height] = dimensions();
  let game: Game;
  try {
    game = await wasm.create(canvas, 42);
    game.frame(0, true);
    if (game.backend() === 'BrowserWebGpu' && (game.lost() || !hasSky(canvas))) {
      game.free();
      throw new Error('WebGPU did not present the opening frame');
    }
  } catch (error) {
    console.warn('Retrying with WebGL2', error);
    // Give the browser a chance to recreate a lost GPU process before asking for a new context.
    await new Promise(resolve => setTimeout(resolve, 300));
    const replacement = canvas.cloneNode(false) as HTMLCanvasElement;
    canvas.replaceWith(replacement);
    game = await wasm.createGl(replacement, 42);
    game.frame(0, true);
  }
  const backend = game.backend() === 'Gl' ? 'WebGL2' : 'WebGPU';
  get('renderer').textContent = 'Renderer · ' + backend;
  console.info('Windkiln renderer', backend);
  window.addEventListener('resize', () => game.resize(...dimensions()));
  return game;
}
