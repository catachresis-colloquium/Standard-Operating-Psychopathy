"""Run the actual prevent-profile checker on a note, three uses and a fault."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import tempfile


def expect(name, doc, code, verdict):
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / 'note.json'
        path.write_text(json.dumps(doc), encoding='utf-8')
        # check.sh selects the private build directory, never a command from the fixture.
        result = subprocess.run(['./tropecheck-rs', path], capture_output=True, text=True, timeout=10)
    actual = result.stdout.strip()
    if result.returncode != code or actual != verdict:
        raise SystemExit(f'{name}: unexpected verdict {result.returncode}: {actual} {result.stderr}')
    print(f'{name}: {actual}')


note = json.loads(Path(__file__).with_name('key-note.ir.json').read_text(encoding='utf-8'))
expect('search from hint', note, 0, 'p-sufficient')

archive = deepcopy(note)
archive['use_model']['output'] = 'sighting'
expect('search from archive (not private!)', archive, 0, 'p-sufficient')

attribution = deepcopy(note)
floor = attribution['use_model']['floor']
for coord in floor['fate'].values():
    coord['k'] = 'Present'
floor['bond']['k'] = 'Intact'
expect('attribute from hint', attribution, 1, 'p-insufficient\twitness=pin-note\tcoord=fate.bearer')

bad = deepcopy(note)
bad['edges'][0]['grade']['bond']['k'] = 'Misbound'
expect('invalid grade', bad, 2, 'validation-fault\tedges/pin-note/grade/bond: '
       'deceptive Misbound is not writable (prevent profile)')
