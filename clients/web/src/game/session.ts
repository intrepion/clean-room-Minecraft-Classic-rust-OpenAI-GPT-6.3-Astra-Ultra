import { setupBlueprints } from "./blueprints";
import { setupSync } from './sync';
import { setupChallenge } from './challenge';
import { controls } from './controls';
import { initialBelt, names } from './materials';
import { get, chime, preferences } from './tools';
import { download, list, write, type World } from './saves';
import type { Game } from './renderer';

export function session(game: Game) {
  const dialog = (id: string) => get<HTMLDialogElement>(id);
  const title = get('title');
  const pauseMenu = dialog('paused');
  const inventory = dialog('inventory');
  const start = get('start');
  const shelf = get('saves');
  const labels = get('save-state');
  const blocks = [...inventory.querySelectorAll<HTMLButtonElement>('button[data-id]')];
  let current: World | undefined;
  let selected = 8;
  let previousLamps = -1;
  let toast = 0;
  let timer = 0;
  let storageWarning = false;

  const active = () => !!current && !document.querySelector('dialog[open]');

  function tip(text: string) {
    const note = get('note');
    note.textContent = text;
    note.hidden = false;
    clearTimeout(toast);
    toast = window.setTimeout(() => { note.hidden = true; }, 3200);
  }

  function showBelt() {
    if (!current) return;
    const belt = current.belt;
    get('hotbar').replaceChildren(...belt.map((id, index) => {
      const button = document.createElement('button');
      const number = document.createElement('small');
      number.textContent = String(index + 1);
      button.title = names[id] + ' (' + (index + 1) + ')';
      button.ariaLabel = names[id];
      button.ariaPressed = String(index === selected);
      button.onclick = () => select(index);
      button.append(blocks[id - 1].querySelector('svg')!.cloneNode(true), number);
      return button;
    }));
    for (const button of blocks) button.ariaPressed = String(+button.dataset.id! === belt[selected]);
    get('material').textContent = names[belt[selected]];
  }

  function select(index: number) {
    if (!current || challenge.running()) return;
    selected = index;
    game.select(current.belt[selected]);
    showBelt();
  }

  function pick(id: number) {
    if (!id || !current || challenge.running()) return;
    const existing = current.belt.indexOf(id);
    if (existing >= 0) return select(existing);
    current.belt[selected] = id;
    select(selected);
  }

  function pause() {
    if (!active()) return;
    if (challenge.running()) return challenge.stop();
    pauseMenu.showModal();
    input.stop();
    void save();
  }

  function browse() {
    if (!active() || challenge.running()) return;
    inventory.showModal();
    input.stop();
  }

  function edit(type: 'undo' | 'redo' | 'place' | 'remove') {
    if (challenge.running()) {
      if (type === 'place') game.edit(true);
      return;
    }
    if (synced.handleEdit(type)) return;
    const changed = type === 'undo' || type === 'redo' ? game[type]() : game.edit(type === 'place');
    if (changed) {
      chime(type === 'remove' ? 174 : 266);
      clearTimeout(timer);
      timer = window.setTimeout(() => void save(), 500);
    } else if (type === 'undo' || type === 'redo') tip('Nothing to ' + type);
    else if (!game.target()) tip('Move closer to a block');
  }

  const input = controls(game, { active, pause, select, pick, edit, tip, inventory: browse });

  async function save() {
    if (!current || challenge.running()) return false;
    const snapshot = current;
    snapshot.data = game.save();
    snapshot.updated = Date.now();
    labels.textContent = 'Saving…';
    try {
      await write(snapshot);
      labels.textContent = 'Saved on this device';
      storageWarning = false;
      return true;
    } catch {
      labels.textContent = 'Could not save. Check browser storage or export a backup.';
      if (!storageWarning) tip(labels.textContent);
      storageWarning = true;
      return false;
    }
  }

  function enter(name: string, seed: number, saved?: World, data?: Uint8Array) {
    if (data) game.load(data);
    else if (saved) game.load(saved.data);
    else game.reset(seed);
    resetBlueprints();
    current = saved ?? {
      id: crypto.getRandomValues(new Uint32Array(4)).join('-'), name, seed: game.seed(), belt: [...initialBelt], updated: Date.now(), data: game.save(),
    };
    for (const panel of document.querySelectorAll<HTMLDialogElement>('dialog[open]')) panel.close();
    title.hidden = true;
    get('play').hidden = false;
    get('world-name').textContent = current.name + ' · Seed ' + game.seed();
    previousLamps = game.lamps();
    get("lit").textContent = "";
    selected = current.belt.indexOf(game.selected());
    if (selected < 0) {
      selected = 8;
      current.belt[selected] = game.selected();
    }
    showBelt();
    input.lock();
    chime(622, .1);
    tip(saved ? 'Welcome back to ' + name : 'Cross the bridge and repair the copper line');
    void save();
  }

  const synced = setupSync(game, (data, name) => enter(name, 42, undefined, data),
    () => current?.id ?? '', tip);
  const challenge = setupChallenge(game, synced, input);
  const resetBlueprints = setupBlueprints(game, () => !synced.live() && !challenge.running(), save);
  get('export').onclick = () => {
    if (current) download(game.save(), current.name);
  };
  const file = get<HTMLInputElement>('file');
  const errorLabel = get('import-error');
  get('import').onclick = () => file.click();
  file.onchange = async () => {
    const backup = file.files?.[0];
    if (!backup) return;
    file.value = '';
    errorLabel.hidden = true;
    try {
      if (backup.size > 1048576) throw new Error('That file is too large for a Windkiln garden.');
      const data = new Uint8Array(await backup.arrayBuffer());
      const name = backup.name.replace(/\.wkiln$/i, '').slice(0, 35) || 'Imported garden';
      if (dialog('library').open) enter(name, 42, undefined, data);
    } catch (error) {
      errorLabel.hidden = false;
      errorLabel.textContent = 'Unable to import. ' + String(error);
    }
  };

  let latest: World | undefined;
  async function refresh() {
    let worlds: World[];
    try {
      worlds = await list();
    } catch {
      shelf.textContent = 'Browser storage unavailable. Use file backups to keep your worlds.';
      start.disabled = false;
      return;
    }
    latest = worlds[0];
    start.disabled = false;
    shelf.replaceChildren();
    if (!worlds.length) shelf.textContent = 'Your saved gardens will appear here.';
    for (const world of worlds) {
      const row = document.createElement('div');
      const button = document.createElement('button');
      const info = document.createElement('small');
      button.textContent = world.name;
      info.textContent = 'Seed ' + world.seed + ' · ' + new Date(world.updated).toLocaleString();
      button.append(info);
      button.onclick = () => {
        try { enter(world.name, world.seed, world); }
        catch (error) { info.textContent = String(error); }
      };
      row.append(button);
      shelf.append(row);
    }
  }
  void refresh();

  start.onclick = () => enter(latest?.name ?? 'Garden Isles', latest?.seed ?? 42, latest);
  get('create').onsubmit = event => {
    event.preventDefault();
    enter(get<HTMLInputElement>('name').value.trim(), get<HTMLInputElement>('seed').valueAsNumber);
  };
  get('pause').onclick = pause;
  get('browse').onclick = browse;
  get('respawn').onclick = () => { game.respawn(); pauseMenu.close(); };
  get('resume').onclick = () => pauseMenu.close();
  for (const panel of [inventory, pauseMenu]) {
    panel.addEventListener('close', () => {
      if (active()) input.lock();
    });
  }
  for (const button of blocks) button.onclick = () => {
    pick(+button.dataset.id!);
    inventory.close();
  };
  get('quit').onclick = async () => {
    if (!await save() && !confirm('Your changes could not be saved. Leave anyway?')) return;
    synced.leave();
    current = undefined;
    pauseMenu.close();
    input.stop();
    title.hidden = false;
    get('play').hidden = true;
    game.reset(42);
    await refresh();
  };
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) pause();
  });
  window.addEventListener('pagehide', () => { synced.leave(); void save(); });
  window.setInterval(() => { if (active()) void save(); }, 8000);

  let last = performance.now();
  return (now: number): boolean | void => {
    const dt = Math.min((now - last) / 1000, .12);
    last = now;
    if (!current) {
      if (!document.querySelector('dialog[open]')) game.frame(dt, true);
      return;
    }
    if (!active()) return;
    input.update(dt);
    game.frame(dt, false);
    get('flight').hidden = !game.flying();
    get('position').hidden = !preferences.coordinates;
    if (preferences.coordinates) {
      get('position').textContent = [...game.position().slice(0, 3)].map(Math.floor).join(' · ');
    }
    if (challenge.running()) return challenge.update();
    synced.flush();
    const lit = game.lamps();
    if (lit !== previousLamps || !get('lit').textContent) {
      get('lit').textContent = lit + (lit === 1 ? ' lamp' : ' lamps') + ' lit';
      if (lit > previousLamps) {
        tip('The wind is powering your lamps!');
        [523, 659, 784].forEach((pitch, i) => chime(pitch, i * .1));
      }
      previousLamps = lit;
    }
  };
}
