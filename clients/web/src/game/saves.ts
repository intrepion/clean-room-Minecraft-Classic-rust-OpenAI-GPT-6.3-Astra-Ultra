export interface World {
  id: string;
  name: string;
  seed: number;
  updated: number;
  belt: number[];
  data: Uint8Array;
}

let opening: Promise<IDBDatabase> | undefined;
function database() {
  return opening ??= new Promise<IDBDatabase>((resolve, reject) => {
    const request = indexedDB.open('windkiln:' + import.meta.env.BASE_URL, 1);
    request.onupgradeneeded = () => request.result.createObjectStore('worlds', { keyPath: 'id' });
    request.onerror = () => reject(request.error);
    request.onsuccess = () => resolve(request.result);
  });
}

async function transaction<T>(mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>) {
  const db = await database();
  return new Promise<T>((resolve, reject) => {
    const tx = db.transaction('worlds', mode);
    const request = run(tx.objectStore('worlds'));
    tx.oncomplete = () => resolve(request.result);
    tx.onabort = () => reject(tx.error);
  });
}

export async function list(): Promise<World[]> {
  const worlds = await transaction('readonly', store => store.getAll());
  return worlds.sort((a, b) => b.updated - a.updated);
}

export function write(world: World) {
  return transaction('readwrite', store => store.put(world));
}

export function download(data: Uint8Array, name: string) {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([Uint8Array.from(data)], { type: 'application/octet-stream' }));
  link.download = name.replace(/[^\p{L}\p{N} _.-]/gu, '_') + '.wkiln';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}
