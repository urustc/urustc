"""Render live README badges from the retained, validated benchmark results."""
from html import escape
import json
import math
from pathlib import Path

import benchmark_hosts
import public_benchmarks
from publish_benchmark_badges import badge_svg

HOSTS = {'epyc': 'EPYC', 'intel': 'Intel', 'github-intel': 'CI Intel'}
# The suites that compare urustc with rustc: their index titles and the speeds that each has.
RUST_SPEEDS = ('compile-O0', 'compile-O3', 'runtime')
RUST = {'rust-self-build': ('Building urustc with rustc and with urustc', RUST_SPEEDS),
        'rust-codegen': ('Rust code generation', RUST_SPEEDS),
        'rust-std': ('Building Rust’s standard library', ('compile-O3',)),
        'rust-crates': ('Compiling well-known crates', ('compile-O0', 'compile-O3')),
        'rust-runtime': ('Running programs of well-known crates', ('runtime',))}
MOVED_MARK = '†'
NEUTRAL = '475569'


def geometric(values):
    values = list(values)
    if not values or any(not math.isfinite(v) or v <= 0 for v in values):
        raise ValueError('missing positive benchmark speedups')
    return math.exp(sum(math.log(v) for v in values) / len(values))


def failing(document, name):
    """The programs that urustc does not build or whose results differ, which the speed leaves out."""
    return document.get('failures', {}).get(name, 0)


def metrics(workload, document):
    """Use the same paired estimates and equal-workload weighting as each report."""
    if workload in RUST:
        values = {name + '-rustc': document['speeds'][name] for name in RUST[workload][1]
                  if name in document['speeds'] or not failing(document, name)}
        if any(not math.isfinite(v) or v <= 0 for v in values.values()):
            raise ValueError('invalid benchmark speedup')
        return values
    values = {}
    for reference in ('gcc', 'clang'):
        if workload == 'godot':
            builds = document['compilation']
            values['build-' + reference] = builds[reference]['cpu'] / builds['cppgm']['cpu']
            # Results without a recorded badge metric predate it and used process CPU time.
            key = document.get('badge_metric', 'cpu')
            values['runtime-' + reference] = geometric(
                row[reference][key]['speed'] for row in document['runtime'].values())
        elif workload == 'simdjson':
            for mode in ('scalar', 'sse'):
                row = document['modes'][mode]
                values[mode + '-compile-' + reference] = row['compilation'][reference]['cpu']['speed']
                values[mode + '-runtime-' + reference] = geometric(
                    test[reference]['cpu']['speed'] for test in row['runtime'].values())
        elif workload == 'index-cpp':
            values['compile-' + reference] = document['compilation'][reference]['cpu']['speed']
            values['runtime-' + reference] = document['runtime']['pairs'][reference + ':all']['geometric_speed']
        else:
            raise ValueError('unknown library benchmark: ' + workload)
    if any(not math.isfinite(v) or v <= 0 for v in values.values()):
        raise ValueError('invalid benchmark speedup')
    return values


def svg(label, caption, value, moved='', failures=0):
    if failures:
        badge = public_benchmarks.speed_badge(label, None, 2, failures)
        return badge_svg(dict(label=label, left_label=caption, message=badge['message'], color=badge['color']))
    message = f'{value:.2f}×' if value is not None else 'n/m'
    color = public_benchmarks.badge_color(value) if value is not None else NEUTRAL
    if not moved or value is None:
        return badge_svg(dict(label=label, left_label=caption, message=message, color=color))
    # A reference binary's own time moved: keep the value, mark it and drop the performance color.
    # The data attributes carry the state through later freshness renders.
    image = badge_svg(dict(label=label + '; reference moved: ' + moved, left_label=caption,
                           message=message + MOVED_MARK, color=NEUTRAL))
    attributes = ''.join(f' data-{name}="{escape(text, quote=True)}"' for name, text in
                         [('original-label', label), ('original-message', message), ('original-color', color),
                          ('reference-moved', moved)])
    return image.replace('<svg ', '<svg' + attributes + ' ', 1)


def reference_moved(directory, document):
    """Workloads whose reference binary moved, per reference, from the drift file of the same run."""
    path = directory / 'reference-drift.json'
    try:
        drift = json.loads(path.read_text())
    except (OSError, ValueError):
        return {}
    metadata = document['metadata']
    if (drift.get('revision'), drift.get('measured_at')) != (metadata['revision'], metadata.get('measured_at')):
        return {}
    moved = {}
    for row in drift.get('moved', []):
        moved.setdefault(row['reference'], []).append(
            f"{row['workload']} {row['previous_seconds'] * 1e3:.2f} to {row['current_seconds'] * 1e3:.2f} ms per pass")
    return {reference: ', '.join(rows) for reference, rows in moved.items()}


def library_badges(directory, workload):
    modes = ('scalar-', 'sse-') if workload == 'simdjson' else ('',)
    compile_phase = 'build' if workload == 'godot' else 'compile'
    names = [mode + phase + '-' + ref for mode in modes
             for phase in (compile_phase, 'runtime') for ref in ('gcc', 'clang')]
    if workload in RUST:
        names = [name + '-rustc' for name in RUST[workload][1]]
    for host, caption in HOSTS.items():
        path = directory / host / 'results.json'
        values, provenance, moved, document = {}, '', {}, {}
        if path.is_file():
            document = json.loads(path.read_text())
            metadata = document['metadata']
            if document['status'] != 'complete' or metadata['dirty']:
                raise ValueError('live badges require validated clean benchmark results')
            values = metrics(workload, document)
            provenance = '; ' + metadata['cpu'] + '; revision ' + metadata['revision']
            if workload == 'godot':
                moved = {'runtime-' + reference: text
                         for reference, text in reference_moved(directory / host, document).items()}
        for name in names:
            (directory / (host + '-' + name + '.svg')).write_text(
                svg(workload + ' ' + name + provenance, caption, values.get(name), moved.get(name, ''),
                    failing(document, name.removesuffix('-rustc')) if workload in RUST else 0))


def rust_badges(target):
    """Render every badge and the host index of the Rust suites, also where nothing is measured yet."""
    for workload, (title, _) in RUST.items():
        (target / workload).mkdir(parents=True, exist_ok=True)
        library_badges(target / workload, workload)
        benchmark_hosts.library_index(target / workload, title + ': hosts')


def public_badges(target, refresh_host=None):
    """Refresh both references from published public data; retain self-build SVGs."""
    for host, caption in HOSTS.items():
        result = target / host / 'results.json'
        rows, provenance = None, ''
        if result.is_file():
            document = json.loads(result.read_text())
            rows = document['programs']
            path = target / host / 'provenance.json'
            if path.is_file():
                data = json.loads(path.read_text())
                provenance = '; ' + data['cpu'] + '; revision ' + data['revision']
        directory = target / host
        directory.mkdir(exist_ok=True)
        for level in ('O0', 'O3'):
            for phase, metric in [('compile', 'compile_cpu_'), ('generated', 'run_cpu_')]:
                for reference in ('gcc', 'clang'):
                    suffix = '-clang' if reference == 'clang' else ''
                    name = level.lower() + '-' + phase + suffix
                    if (directory / (name + '.svg')).exists() and host != refresh_host:
                        continue
                    if rows is None:
                        content = svg(name, caption, None)
                    else:
                        value = public_benchmarks.speed_badge(name,
                            public_benchmarks.mean_ratio(rows, metric + level, reference)[0], 2,
                            sum(row['status'] != 'ok' for row in rows))
                        value.update(left_label=caption, label='Public ' + level + ' ' + phase + ' vs ' + reference + provenance)
                        content = badge_svg(value)
                    (directory / (name + '.svg')).write_text(content)
        for name in ('self-built', 'self-compile', 'self-built-clang', 'self-compile-clang'):
            path = directory / (name + '.svg')
            if not path.exists():
                path.write_text(svg(name, caption, None))
    benchmark_hosts.library_index(target, 'Public benchmark hosts', metadata_name='provenance.json',
                                  index_name='public-hosts.md')
    benchmark_hosts.library_index(target, 'Compiler build and codegen hosts',
                                  metadata_name='self-build-provenance.json',
                                  report_name='self-build.md', index_name='self-build-hosts.md')
