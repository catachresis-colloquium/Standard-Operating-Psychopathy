/* Render tools/iso.html to a single self-contained static HTML file for
   viewing or sharing. Inlines the two scripts the page depends on, so the
   result opens from disk with no server and no relative paths.

   Usage: bun tools/iso_preview.js (add --stdout to redirect the HTML) */
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..');
const out = path.join(root, 'tools/iso.standalone.html');
const args = process.argv.slice(2);
if (args.length > 1 || (args.length === 1 && args[0] !== '--stdout')) {
  throw new Error('Usage: bun tools/iso_preview.js [--stdout]');
}

const page = fs.readFileSync(path.join(root, 'tools/iso.html'), 'utf8');
const inline = (file) =>
  `<script>\n/* sektor4/${file} */\n${fs.readFileSync(path.join(root, 'sektor4', file), 'utf8')}\n</script>`;

const standalone = page
  .replace('<script src="../sektor4/config.js"></script>', inline('config.js'))
  .replace('<script src="../sektor4/world.js"></script>', inline('world.js'));

if (standalone.includes('../sektor4/config.js') || standalone.includes('../sektor4/world.js')) {
  throw new Error('a script tag was left unresolved');
}

if (args.length) {
  process.stdout.write(standalone);
} else {
  fs.writeFileSync(out, standalone);
  console.log(`${path.relative(root, out)} — ${(standalone.length / 1024).toFixed(1)} kB`);
}
