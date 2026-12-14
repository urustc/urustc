#!/usr/bin/env python3
"""Export an independent lesson or an ordered track of reviewed starters."""
import argparse
from pathlib import Path
import re
import shutil
import tomllib

from features import ROOT, STAGED

LESSONS = ROOT / 'assignments'
COMMON = ('LICENSE', 'NOTICE', 'rust-toolchain.toml')


def dependencies(lesson):
    """Resolve working services in dependency order without supplying the solution."""
    support = lesson.get('support', {})
    assigned = set(lesson['implements'])
    resolved = {}
    visiting = set()

    def visit(name):
        if name in resolved:
            return
        if name in assigned:
            raise ValueError(f'Cannot supply the student implementation of {name}')
        if name not in support:
            raise ValueError(f'Missing support for {name}')
        if name in visiting:
            raise ValueError(f'Cyclic support dependency at {name}')
        visiting.add(name)
        for required in support[name].get('requires', []):
            visit(required)
        visiting.remove(name)
        resolved[name] = support[name]['files']

    for name in lesson['supplied']:
        visit(name)
    return resolved


def check_file(root, item):
    path = root / item
    if (not path.is_relative_to(root) or path.resolve() != path
            or not path.is_file() or str(path.relative_to(root)) != item):
        raise ValueError(f'Expected a regular starter file under {root}: {item}')
    return path


def prepare(name):
    if not isinstance(name, str) or not re.fullmatch('[a-z][a-z0-9]*(-[a-z0-9]+)*', name):
        raise ValueError(f'Invalid lesson ID {name!r}')
    starter = LESSONS / name
    manifest = check_file(starter, 'lesson.toml')
    lesson = tomllib.loads(manifest.read_text())
    if lesson['id'] != name or not lesson['implements'] or not lesson['editable']:
        raise ValueError(f'Invalid lesson contract for {name}')
    missing = set(lesson['integration']) - STAGED.keys()
    if missing:
        raise ValueError(f'Unknown integration features {sorted(missing)}')
    support = dependencies(lesson)
    files = {item: check_file(ROOT, item) for item in COMMON}
    for group in (lesson['files'], lesson['editable'], *support.values()):
        for item in group:
            if item in files:
                raise ValueError(f'Conflicting providers for {item}')
            files[item] = check_file(starter, item)
    if 'README.md' not in files:
        raise ValueError(f'Missing instructions for {name}')
    return lesson, support, files


def plan(source, track):
    if track:
        spec = tomllib.loads(Path(source).read_text())
        names = spec['lessons']
        if not isinstance(names, list) or not names or len(names) != len(set(names)):
            raise ValueError('A track needs a nonempty list of distinct lesson IDs')
        lines = ['# ' + spec['title'], '']
    else:
        names = [source]
        lines = []
    outputs = {}
    for order, name in enumerate(names, 1):
        lesson, support, files = prepare(name)
        folder = f'{order:02}-{name}' if track else '.'
        outputs[folder] = files
        lines.extend([
            f"## [{lesson['title']}]({folder}/README.md)",
            '',
            f"Lesson `{name}` revision {lesson['revision']}. Requires {lesson['prerequisites']}.",
            '',
            f"* Implement {', '.join(lesson['implements'])} in {', '.join(lesson['editable'])}.",
            f"* Supplied support includes {', '.join(support) or 'no additional services'}.",
            f"* Integration checks cover {', '.join(lesson['integration']) or 'the standalone tests only'}.",
            f"* Run `{lesson['test']}` from `{folder}/`.",
            '',
        ])
    return outputs, '\n'.join(lines)


def export(source, destination, track=False):
    outputs, index = plan(source, track)
    destination.mkdir(parents=True)
    for folder, files in outputs.items():
        for item, path in files.items():
            target = destination / folder / item
            target.parent.mkdir(exist_ok=True, parents=True)
            shutil.copyfile(path, target)
    if track:
        (destination / 'README.md').write_text(index)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--track', action='store_true', help='read an ordered TOML track')
    parser.add_argument('--preview', action='store_true', help='check dependencies and print the index')
    parser.add_argument('source', help='lesson ID or track file with --track')
    parser.add_argument('destination', nargs='?', type=Path)
    args = parser.parse_args()
    if args.preview == bool(args.destination):
        parser.error('Choose a destination or --preview')
    try:
        if args.preview:
            print(plan(args.source, args.track)[1])
        else:
            export(args.source, args.destination, args.track)
    except (OSError, KeyError, TypeError, ValueError) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
