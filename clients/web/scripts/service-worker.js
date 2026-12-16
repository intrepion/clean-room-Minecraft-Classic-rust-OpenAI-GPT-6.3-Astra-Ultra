// The build prepends assets and version before publishing this worker.
const scope = self.registration.scope;
const prefix = 'windkiln:' + scope + ':';
const current = prefix + version;
const urls = new Set(assets.map(path => new URL(path, scope).href));

self.addEventListener('install', event => {
  event.waitUntil(caches.open(current).then(cache =>
    cache.addAll([...urls].map(url => new Request(url, { cache: 'reload' })))
  ));
});

self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    for (const name of await caches.keys()) {
      if (name.startsWith(prefix) && name !== current) await caches.delete(name);
    }
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', event => {
  if (event.request.method !== 'GET') return;
  const url = new URL(event.request.url);
  if (event.request.mode === 'navigate') {
    url.search = '';
    url.pathname = url.pathname.replace(/index\.html$/, '').replace(/\/?$/, '/');
  }
  if (!urls.has(url.href)) return;
  event.respondWith((async () => {
    const cache = await caches.open(current);
    return (await cache.match(url)) ?? fetch(event.request);
  })());
});
