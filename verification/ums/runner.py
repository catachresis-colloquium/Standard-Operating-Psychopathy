"""Private design-time producer for the one fixed No tea left experiment.

UMS supplies the model on stdin (SDK) or via --request (CLI). The executable
and output path are operator arguments, never selected by profile content.
Only the Rust author example runs game rules. No UMS or Enaction linkage.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError('duplicate key')
    return obj


def parse(stream):
    data = stream.read(4097)
    if len(data) > 4096:
        raise ValueError('oversize request')
    doc = json.loads(data.decode('utf-8'), object_pairs_hook=unique)
    # Exact closed subset of the studio envelope. No scripting, path, seed
    # policy, authority, event ID, belief or attribution is editable here.
    if (not isinstance(doc, dict) or
            set(doc) != {'adapterContract', 'profile', 'profileVersion', 'seed', 'model'} or
            doc['adapterContract'] != 'ums-enaction-preview/1' or doc['profile'] != 'sop-ward' or
            doc['profileVersion'] != '0.1.0' or type(doc['seed']) is not int or doc['seed'] != 0):
        raise ValueError('unsupported ward request')
    m = doc['model']
    if (not isinstance(m, dict) or set(m) != {'scenario', 'key', 'lenChecks'} or
            m['scenario'] != 'no-tea' or m['key'] not in ('tin', 'drawer') or
            type(m['lenChecks']) is not bool):
        raise ValueError('unsupported ward model')
    return m


def canonical(value):
    # Only internally generated ASCII strings, ASCII keys and small integers:
    # byte order here is JCS order. Not a canonicaliser for arbitrary JSON.
    return json.dumps(value, sort_keys=True, separators=(',', ':')).encode('ascii')


def envelope(model, author):
    key = model['key']
    source = 'checked' if model['lenChecks'] else 'copied'
    rows = subprocess.check_output([author, key, source], env={}, timeout=5).decode('ascii').splitlines()
    # Truth is closed over the stated atoms. It comes from the known opening
    # and the script (no move before pin, Len answers honestly), NOT a belief
    # or a majority of identical utterances. All claims are time-qualified.
    truth = {
        'sop/key-at-tin-at-opening': key == 'tin',
        'sop/key-not-at-tin-at-opening': key != 'tin',
        'sop/key-at-drawer-at-opening': key == 'drawer',
        'sop/note-named-tin': key == 'tin',
        'sop/note-named-drawer': key == 'drawer',
        'sop/len-said-checked': source == 'checked',
        'sop/len-said-copied': source == 'copied',
    }
    events, beliefs = [], []
    for index, row in enumerate(rows, 1):
        tick, action, value = row.split()
        tick = int(tick)
        # Interpret a recollection as a suspicion in this preview profile,
        # never as a sighting. Certainty about words does not certify the key.
        match action:
            case 'recall':
                who, origin, kind = 'margaret', 'memory', 'inference'
                observed = claim = f'sop/key-at-{value}-at-opening'
                status, lower, upper = 'suspected', 4000, 8000
            case 'found' | 'empty':
                who, origin, kind = 'margaret', 'inspection', 'observation'
                claim = f'sop/key-at-{value}-at-opening'
                observed = claim if action == 'found' else f'sop/key-not-at-{value}-at-opening'
                status, lower, upper = ('certain', 10000, 10000) if action == 'found' else ('rejected', 0, 0)
            case 'read' | 'answer':
                who, kind = 'dennis', 'communication'
                origin = 'board' if action == 'read' else 'len'
                observed = claim = f'sop/note-named-{value}' if action == 'read' else f'sop/len-said-{value}'
                status, lower, upper = 'certain', 10000, 10000
            case _:
                raise ValueError('unrecognised observation')
        if action != 'recall' and not truth[observed]:
            raise ValueError('unexpected observation in fixed scenario')
        events.append(dict(event_id=index, sequence=index, tick=tick, kind=kind, observer=who,
                           subject={'agent': 'len'} if origin == 'len' else 'world',
                           proposition=observed, confidence=4000 if action == 'recall' else 10000,
                           provenance={'origin': origin}))
        belief = dict(belief_id=index, bearer=who, status=status, proposition=claim,
                      confidence=dict(belief=lower, plausibility=upper),
                      source_events=[index], valid_from=tick)
        if index == 2:  # first search revises Margaret's opening recollection
            belief['supersedes'] = dict(belief=1, because=index)
        beliefs.append(belief)

    expected = ['recall', 'found'] if key == 'tin' else ['recall', 'empty', 'found']
    if [r.split()[1] for r in rows] != expected + ['read', 'answer'] or rows[0] != '0 recall tin':
        raise ValueError('wrong morning experiment')
    kernel = dict(major=2, minor=0)
    version = dict(major=0, minor=1)
    manifest = dict(kernel_version=kernel, schema_version=version, migration_from=version,
                    profile=dict(id='sop-ward', version=version, targets_kernel=kernel),
                    seed={'fixed': 0}, source=f'sop-ward:no-tea/{key}/{source}',
                    guarantees=['sop-ward/replay-deterministic'])
    package = dict(manifest=manifest, events=events, beliefs=beliefs)
    manifest['digest'] = hashlib.sha256(canonical(package)).hexdigest()
    stated = {entry['proposition'] for entry in events + beliefs}
    return dict(contract='enaction-runner-output/2', package=package,
                world_truth=sorted(p for p in stated if truth[p]))


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument('--author', required=True, type=Path)
    parser.add_argument('--request', type=Path)
    parser.add_argument('--emit-epistemic', required=True, type=Path)
    args = parser.parse_args()
    with args.request.open('rb') if args.request else sys.stdin.buffer as stream:
        model = parse(stream)
    data = canonical(envelope(model, args.author.resolve(strict=True)))
    with args.emit_epistemic.open('xb') as output:
        output.write(data)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, KeyError, RecursionError, subprocess.SubprocessError) as exc:
        raise SystemExit(f'Ward preview failed: {exc}') from None
