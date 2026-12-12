"""Run the actual ward producer, and optionally both external CLI tools."""
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from jsonschema import Draft202012Validator as Validator

here = Path(__file__).resolve().parent
schemas = Path(sys.argv[1]) / 'adapters/enaction'
bin_dir = Path(sys.argv[2]).resolve()
runner = [sys.executable, str(here / 'runner.py'), '--author', str(bin_dir / 'examples/author')]
policies = str(here / 'policies.json')


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def schema(path):
    value = json.loads(path.read_bytes())
    Validator.check_schema(value)
    return Validator(value)


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':')).encode('ascii')


def produce(data, valid=True):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / 'ward.json'
        result = subprocess.run(runner + ['--emit-epistemic', str(path)], input=data,
                                capture_output=True, timeout=10)
        if not valid:
            require(result.returncode == 1 and b'Ward preview failed:' in result.stderr
                    and not path.exists(), 'No clean refusal of invalid request')
            return None
        result.check_returncode()
        return path.read_bytes()


def chain(doc, data):
    studio, validator = (str(Path(arg).resolve(strict=True)) for arg in sys.argv[3:5])
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / 'request.json'
        path.write_bytes(encode(doc))
        cmd = [studio, 'preview', '--runner', runner[0], '--validator', validator,
               '--policies', policies, '--runner-output-flag=--emit-epistemic']
        cmd.extend('--runner-arg=' + arg for arg in runner[1:] + ['--request', str(path)])
        result = json.loads(subprocess.check_output(cmd, timeout=30))
        response.validate(result)
        require(result['runnerOutput'] == {'bytes': len(data), 'document': json.loads(data)}
                and result['validation']['stdout'].encode() == data + b'\n', 'Studio/validator byte mismatch')
        report = subprocess.check_output(cmd + ['--explain'], timeout=30)
        divergences = b'1' if doc['model']['key'] == 'drawer' else b'0'
        require(b'diverges-from-world: ' + divergences + b';' in report.split(b'agent ')[0]
                and b'replaces belief 1 because of event 2' in report
                and b'leak-verdict: unverified' in report, 'Unexpected studio explanation')

    def refused(bad, rule, path):
        result = subprocess.run([validator, '--policies', policies], input=encode(bad),
                                capture_output=True, timeout=10)
        require(result.returncode == 1 and any((e['rule'], e['path']) == (rule, path)
                for e in json.loads(result.stdout)['faults']), f'No {rule} refusal at {path}')

    bad = json.loads(data)
    bad['package']['manifest']['source'] = 'edited'
    refused(bad, 'digest-matches', 'package.manifest.digest')
    bad = json.loads(data)
    package = bad['package']
    package['beliefs'][1]['supersedes']['because'] = 1
    # Recompute a good digest: otherwise we would not have tested the link.
    del package['manifest']['digest']
    package['manifest']['digest'] = sha256(encode(package)).hexdigest()
    refused(bad, 'supersession-cause-new', 'package.beliefs[belief_id=2].supersedes.because')
    refused({**json.loads(data), 'private_source': 3}, 'UnknownField', 'private_source')


outer = schema(schemas / 'preview-request.schema.json')
response = schema(schemas / 'preview-response.schema.json')
inner = schema(here / 'model.schema.json')
request = json.loads((here / 'no-tea.preview.json').read_bytes())
outer.validate(request)
model = request['model']
inner.validate(model)
require(model == {'scenario': 'no-tea', 'key': 'tin', 'lenChecks': False}, 'Unexpected baseline')

# All four malformed models pass the actual studio envelope. Both the game
# schema and the separate process must refuse them, before writing anything.
for change in [{'key': 'unknown'}, {'script': 'no'}, {'witness': 'len'}, {'lenChecks': 1}]:
    bad = {**model, **change}
    outer.validate({**request, 'model': bad})
    require(not inner.is_valid(bad), f'Bad model accepted: {bad}')
    produce(encode({**request, 'model': bad}), valid=False)
for change in [{'seed': True}, {'seed': 1}, {'profile': 'other'}, {'profileVersion': '2.0.0'}]:
    produce(encode({**request, **change}), valid=False)
produce(b'{"seed":0,' + encode(request)[1:], valid=False)

for key in ('tin', 'drawer'):
    for checks in (False, True):
        doc = deepcopy(request)
        doc['model'].update(key=key, lenChecks=checks)
        inner.validate(doc['model'])
        data = produce(encode(doc))
        require(produce(encode(doc)) == data, 'Replay mismatch')
        output = json.loads(data)
        package = output['package']
        digest = package['manifest'].pop('digest')
        require(sha256(encode(package)).hexdigest() == digest, 'Bad package digest')
        expected = {f'sop/key-at-{key}-at-opening', f'sop/note-named-{key}',
                    'sop/len-said-checked' if checks else 'sop/len-said-copied'}
        if key == 'drawer':
            expected.add('sop/key-not-at-tin-at-opening')
        require(output['world_truth'] == sorted(expected), 'Missing or false world atom')
        a, b = package['beliefs'][:2]
        require(a['status'] == 'suspected' and a['proposition'] == b['proposition'] and
                b['status'] == ('certain' if key == 'tin' else 'rejected') and
                b['supersedes'] == {'belief': 1, 'because': 2}, 'Bad recollection history')
        if len(sys.argv) == 5:
            chain(doc, data)
            print(f'{key}, lenChecks={checks}: UMS replay identical, Enaction accepted, controls refused')
        else:
            print(f'{key}, lenChecks={checks}: repeatable local producer only')
