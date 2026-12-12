/* Render tools/iso.html to a single self-contained static HTML file for
   viewing or sharing. Inlines the two scripts the page depends on, so the
   result opens from disk with no server and no relative paths.

   Usage: node tools/iso_preview.js [out.html] */
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..');
const out = process.argv[2] || path.join(root, 'tools/iso.standalone.html');

const page = fs.readFileSync(path.join(root, 'tools/iso.html'), 'utf8');
const inline = (file) =>
  `<script>\n/* ${file} */\n${fs.readFileSync(path.join(root, file), 'utf8')}\n</script>`;

const standalone = page
  .replace('<script src="../sektor4/config.js"></script>', inline('sektor4/config.js'))
  .replace('<script src="../sektor4/world.js"></script>', inline('sektor4/world.js'));

if (standalone.includes('../sektor4/config.js') || standalone.includes('../sektor4/world.js')) {
  throw new Error('a script tag was left unresolved');
}

fs.writeFileSync(out, standalone);
console.log(`${path.relative(root, out)} — ${(standalone.length / 1024).toFixed(1)} kB`);
