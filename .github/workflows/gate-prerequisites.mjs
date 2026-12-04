import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy',
  'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
  'wine', 'x86_64-w64-mingw32-gcc', 'eslint', 'prettier',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const quote = (value) => `'${value.replaceAll("'", "'\\''")}'`;

function runGate({ missing, target, rustupFails, module, component, workflow } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    writeFileSync(join(root, 'tools/gate.sh'), gate);
    if (workflow !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/test.yml'), workflow);
    }
    const jsTools = join(root, 'js-tools');
    for (const name of ['@types/node', 'typescript-eslint']) {
      if (module !== name) mkdirSync(join(jsTools, 'node_modules', name), { recursive: true });
    }
    for (const name of tools) {
      if (name === missing) continue;
      let body = 'exit 0';
      if (name === 'cargo') {
        body = `if [ "$2" = --version ]; then
  if [ "$1" = ${quote(component ?? '')} ]; then exit 1; fi
  exit 0
fi
printf '%s\\n' 'unexpected cargo invocation' >&2
exit 73`;
      } else if (name === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((t) => t !== target).map(quote).join(' ')}`;
      } else if (name === 'node') {
        body = `if [ "$1" = --test ]; then exit 0; fi\nexec ${quote(process.execPath)} "$@"`;
      } else if (name === 'perl' || name === 'python3') {
        body = `case "$*" in *${quote(module ?? 'never-missing')}*) exit 1;; esac\nexit 0`;
      }
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
      encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: jsTools },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failsEarly(options, message) {
  const result = runGate(options);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`Given missing ${name}, when the gate runs, then it fails before builds`, () => {
    failsEarly({ missing: name }, `required tool ${name} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it names the target`, () => {
    failsEarly({ target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate runs, then it reports the listing failure', () => {
  failsEarly({ rustupFails: true }, 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', '@types/node', 'typescript-eslint']) {
  test(`Given missing ${module}, when the gate runs, then it names the module`, () => {
    const language = module === 'pytest' ? 'Python' : module.includes('::') ? 'Perl' : 'JavaScript';
    failsEarly({ module }, `required ${language} module ${module} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${name}, when the gate runs, then it names the component`, () => {
    failsEarly({ component }, `required Rust component ${name} is missing`);
  });
}
test('Given an unpinned workflow action, when checked, then the gate fails', () => {
  failsEarly({ workflow: 'steps:\n  - uses: actions/checkout@v4\n' }, 'workflow action must be pinned by full commit hash');
});
for (const workflow of [undefined, 'steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n']) {
  test(`Given ${workflow === undefined ? 'no workflow' : 'a pinned action'}, when checked, then builds are reached`, () => {
    const result = runGate({ workflow });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

test('Given the language checks, when inspected, then only repository-file skips remain', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
  assert.doesNotMatch(gate, /^have(?:_go|_xll)?\(\)|CGO_ENABLED=0 go test/m);
  assert.equal((gate.match(/rustup target list --installed/g) ?? []).length, 1);
  assert.match(gate, /eslint --config excel\/eslint\.config\.mjs --max-warnings 0/);
});

for (const action of [
  'actions/checkout@v4',
  'actions/checkout@0123456789abcdef0123456789abcdef01234567',
  'actions/checkout@0123456789abcdef0123456789abcdef0123456 # v4',
  'actions/checkout@0123456789abcdef0123456789abcdef012345678 # v4',
  './local-action',
]) {
  test(`Given invalid action ${action}, when checked, then the gate fails`, () => {
    failsEarly({ workflow: `steps:\n  - uses: ${action}\n` }, 'workflow action must be pinned by full commit hash');
  });
}
