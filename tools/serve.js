// Local author previews. Register only the fixed public assets for these pages.
import { join } from 'node:path';

const root = join(import.meta.dir, '..');
const files = [
  'sektor4/index.html', 'sektor4/style.css', 'sektor4/config.js', 'sektor4/audio.js',
  'sektor4/world.js', 'sektor4/ai.js', 'sektor4/render.js', 'sektor4/ui.js', 'sektor4/main.js',
  'tools/iso.html', 'tools/ward4.html', 'tools/st-gabriels.html',
  'tools/ward_recording.html', 'tools/ward_recording.js',
  'crates/sop-ward/examples/dennis-recording.frames.jsonl',
];
const routes = Object.fromEntries(files.map(file => ['/' + file, () => new Response(Bun.file(join(root, file)))]));
routes['/'] = routes['/sektor4/'] = routes['/sektor4/index.html'];
const server = Bun.serve({ hostname: '127.0.0.1', port: 8000, routes,
  fetch() { return new Response('Not found', { status: 404 }); },
});
console.log('Local preview at ' + server.url);
