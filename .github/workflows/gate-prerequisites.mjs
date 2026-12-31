import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy',
  'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
  'wine', 'x86_64-w64-mingw32-gcc', 'eslint', 'prettier',
  'qemu-aarch64', 'aarch64-linux-gnu-gcc', 'R', 'Rscript',
  'gprbuild', 'gprls', 'gnatformat', 'gnatprove', 'gnatcheck', 'gfortran', 'fpm',
  'javac', 'java', 'javadoc', 'jar', 'dotnet', 'kotlinc', 'php', 'swift',
  'pyright', 'maturin', 'pkg-config', 'gofmt', 'bash', 'sh', 'git', 'nice',
  'find', 'sort', 'grep', 'sed', 'awk', 'cat', 'cp', 'rm', 'mkdir', 'mktemp',
  'tar', 'timeout', 'tee', 'touch', 'cut', 'head', 'tail', 'wc', 'diff',
  'dirname', 'readlink', 'chmod',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
const quote = (value) => `'${value.replaceAll("'", "'\\''")}'`;

function runGate({ missing, target, rustupFails, module, component, workflow, review } = {}) {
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
      if ([missing].flat().includes(name)) continue;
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
      } else if (['perl', 'python3', 'Rscript', 'gprls', 'php'].includes(name)) {
        body = `case "$*" in *${quote(module ?? 'never-missing')}*) exit 1;; esac\nexit 0`;
      }
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
      encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: jsTools, ...(review ? { SKYBUILD_REVIEW_BASE: 'test' } : {}) },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failsEarly(options, message) {
  const result = runGate(options);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`Given missing ${name}, when the gate runs, then it fails before builds`, () => {
    failsEarly({ missing: name }, `MISSING TOOL: ${name}`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it names the target`, () => {
    failsEarly({ target }, `MISSING TOOL: Rust target ${target}`);
  });
}
test('Given failing rustup, when the gate runs, then it reports the listing failure', () => {
  failsEarly({ rustupFails: true }, 'MISSING TOOL: Rust targets (listing failed)');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'setuptools', 'wheel', 'pip', 'venv', 'mpmath', 'numpy', 'scipy', 'testthat', 'codetools', 'aunit', 'ffi', '@types/node', 'typescript-eslint']) {
  test(`Given missing ${module}, when the gate runs, then it names the module`, () => {
    failsEarly({ module }, `MISSING TOOL: ${module}`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${name}, when the gate runs, then it names the component`, () => {
    failsEarly({ component }, `MISSING TOOL: ${name}`);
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
  assert.doesNotMatch(gate, /SKIPPED:/);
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

function releaseCheck(change = () => {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
    const zenodo = readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');
    const files = { citation, zenodo };
    change(files);
    writeFileSync(join(root, 'CITATION.cff'), files.citation);
    writeFileSync(join(root, '.zenodo.json'), files.zenodo);
    const step = gate.match(/step "release files: CITATION\.cff and \.zenodo\.json"\n([\s\S]*?)\n(?=step )/);
    assert.ok(step, 'release validation step must exist');
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', step[1]], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given real release files, when validated, then empty owner fields pass', () => {
  const result = releaseCheck();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'orcid', 'date-released']) {
  test(`Given filled CFF ${field}, when validated, then release files fail`, () => {
    const result = releaseCheck((files) => { files.citation += `\n${field}: "filled"\n`; });
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`Given invalid Zenodo ${field}, when validated, then release files fail`, () => {
    const result = releaseCheck((files) => {
      const value = JSON.parse(files.zenodo);
      if (field === 'orcid') value.creators[0].orcid = 'filled';
      else value[field] = 'filled';
      files.zenodo = JSON.stringify(value);
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
test('Given malformed Zenodo JSON, when validated, then release files fail', () => {
  const result = releaseCheck((files) => { files.zenodo = '{'; });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

test('Given explicitly empty CFF owner fields, when validated, then release files pass', () => {
  const result = releaseCheck((files) => {
    files.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test('Given a filled author ORCID, when validated, then release files fail', () => {
  const result = releaseCheck((files) => {
    files.citation = files.citation.replace('    given-names:', '    orcid: "filled"\n    given-names:');
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});
test('Given a second creator with an ORCID, when validated, then release files fail', () => {
  const result = releaseCheck((files) => {
    const value = JSON.parse(files.zenodo);
    value.creators.push({ name: 'Example', orcid: 'filled' });
    files.zenodo = JSON.stringify(value);
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});
for (const field of ['cff-version', 'title', 'license']) {
  test(`Given missing CFF ${field}, when validated, then release files fail`, () => {
    const result = releaseCheck((files) => {
      files.citation = files.citation.replace(new RegExp(`^${field}:.*\\n`, 'm'), '');
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}

test('Given CI workflow, when inspected, then push and pull requests run the gate in the shared image', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  const actions = [...workflow.matchAll(/uses: (\S+)(.*)/g)];
  assert.equal(actions.length, 1);
  assert.match(actions[0][1], /^actions\/checkout@[a-f0-9]{40}$/);
  assert.match(actions[0][2], /^ # v\d+\.\d+\.\d+$/);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const index = workflow.indexOf(command);
    assert.ok(index > previous, `missing or out-of-order command: ${command}`);
    previous = index;
  }
  assert.doesNotMatch(workflow, /rustup|setup-node|setup-go|apt-get|npm install|go install|pip install/);
  assert.doesNotMatch(workflow, /secrets\./);
});

test('Given the gate job, when inspected, then it runs in the shared image by its sha256 digest', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const image = workflow.match(/^ {4}container:\n {6}image: (\S+)$/m);
  assert.ok(image, 'gate job must declare a container image');
  assert.match(image[1], /^ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/);
  assert.equal(image[1], 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9');
  assert.doesNotMatch(workflow, /ricemath-gate:(?!.*@sha256)/);
});

test('Given the gate checkout, when inspected, then it fetches full history and marks the workspace safe', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[a-f0-9]{40} # v\d+\.\d+\.\d+\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(workflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  const checkout = workflow.indexOf('uses: actions/checkout@');
  const safe = workflow.indexOf('safe.directory');
  assert.ok(checkout > 0 && safe > checkout, 'safe.directory must follow the checkout');
});

test('Given gate-setup.sh, when inspected, then it installs no tool or language', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.doesNotMatch(setup, /apt-get|apt |sudo|rustup|npm |npm$|go install|\bpip\b|python3 -m|install |curl |wget /m);
  assert.match(setup, /^\s*cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"$/m);
});

const repoRoot = new URL('../..', import.meta.url).pathname;
let repoList;
function packageList() {
  if (repoList === undefined) {
    const real = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repoRoot, encoding: 'utf8', timeout: 50000,
    });
    assert.equal(real.status, 0, real.stderr);
    repoList = real.stdout;
  }
  return repoList;
}

function packageCheck(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list);
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat ${quote(join(root, 'list.txt'))}\nexit ${exitCode}\n`, { mode: 0o755 });
    const step = gate.match(/step "crates\.io package: file list and size"\n([\s\S]*?)\n(?=step )/);
    assert.ok(step, 'crates.io package step must exist');
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', step[1]], {
      cwd: root, encoding: 'utf8', timeout: 5000, env: { PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when checked, then the package step passes', () => {
  const result = packageCheck(packageList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('Given an extra tools/gate.sh path, when checked, then the package step names it and fails', () => {
  const result = packageCheck(`${packageList()}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /tools\/gate\.sh/);
});
test('Given a list without LICENSE-MIT, when checked, then the package step fails', () => {
  const result = packageCheck(packageList().replace(/^LICENSE-MIT\n/m, ''));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /LICENSE-MIT/);
});
test('Given a cargo that exits 1, when checked, then the package step fails', () => {
  const result = packageCheck(packageList(), 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\n(?=\S)/m);
  assert.equal([...workflow.matchAll(/^on:/gm)].length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./);
  const jobs = workflow.slice(workflow.indexOf('\njobs:\n'));
  const check = jobs.slice(jobs.indexOf('\n  check:\n'), jobs.indexOf('\n  publish-crate:\n'));
  const publish = jobs.slice(jobs.indexOf('\n  publish-crate:\n'));
  assert.ok(check.length > 0 && publish.length > 0, 'jobs check and publish-crate must exist');
  assert.doesNotMatch(check, /tools\/gate\.sh|id-token|environment:/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  assert.equal([...workflow.matchAll(/CARGO_REGISTRY_TOKEN/g)].length, 1);
  const publishSteps = publish.split('\n      - ').slice(1);
  const publishStep = publishSteps.find((step) => step.startsWith('run: cargo publish --locked\n'));
  assert.ok(publishStep, 'missing cargo publish step');
  assert.match(publishStep, /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishStep, /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"[\s\S]*cargo package --locked/);
  for (const [, action, tag] of workflow.matchAll(/uses: (\S+)(.*)/g)) {
    assert.match(action, /^[\w.-]+\/[\w.-]+@[a-f0-9]{40}$/);
    assert.match(tag, /^ # (v\d+\.\d+(\.\d+)?|stable)$/);
  }
}

test('Given the release workflow, when inspected, then it publishes only from a pushed tag with trusted publishing', () => {
  checkReleaseWorkflow(readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

const releaseMutants = [
  ['a stored token secret', (w) => w.replace('      - run: cargo package --locked\n',
    '      - run: cargo package --locked\n      - run: echo ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')],
  ['id-token moved to the check job', (w) => w
    .replace('      contents: read\n      id-token: write\n', '      contents: read\n')
    .replace('    runs-on: ubuntu-24.04\n    steps:\n', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n')],
  ['no crates-io environment', (w) => w.replace('    environment: crates-io\n', '')],
  ['the full gate in the check job', (w) => w.replace('      - run: cargo package --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n')],
];
for (const [name, mutate] of releaseMutants) {
  test(`Given the release workflow with ${name}, when checked, then the workflow fails`, () => {
    const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
    const changed = mutate(workflow);
    assert.notEqual(changed, workflow, 'mutation must change the workflow');
    assert.throws(() => checkReleaseWorkflow(changed), { name: 'AssertionError' });
  });
}

// Execute only command stubs. Setup may only fetch crates from the repository lockfiles.
function setupCalls(source) {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    const trace = join(root, 'calls');
    for (const name of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo', 'apt-get', 'pip']) {
      writeFileSync(join(bin, name), `#!/bin/bash\nprintf '%s' ${quote(name)} >> ${quote(trace)}\nprintf ' %s' "$@" >> ${quote(trace)}\nprintf '\\n' >> ${quote(trace)}\n`, { mode: 0o755 });
    }
    const script = join(root, 'setup.sh');
    // Drop the script's own cd, so git ls-files runs in the repository root.
    writeFileSync(script, source.replace(/^cd .*$/m, `cd ${quote(repoRoot)}`));
    const result = spawnSync('/bin/bash', [script], {
      encoding: 'utf8', timeout: 20000, env: { HOME: root, PATH: `${bin}:${process.env.PATH}` },
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return existsSync(trace) ? readFileSync(trace, 'utf8') : '';
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const setupSource = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
test('Given the gate setup, when it runs, then it only runs locked cargo fetches', () => {
  const calls = setupCalls(setupSource);
  assert.ok(calls.length > 0, 'setup must fetch at least one lockfile');
  for (const line of calls.trim().split('\n')) {
    assert.match(line, /^cargo fetch --locked --manifest-path \S+\/Cargo\.toml$/, line);
  }
});

test('Given the gate setup with a tool installation, when checked, then the trace names it', () => {
  const calls = setupCalls(`${setupSource}\nsudo apt-get install -y clang-tidy\n`);
  assert.match(calls, /^sudo apt-get install -y clang-tidy$/m);
});

test('Given tracked Rust lockfiles, when setup runs, then each has a locked fetch', () => {
  const result = spawnSync('git', ['ls-files', '-z', '--', '*Cargo.lock'], {
    cwd: repoRoot, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 0, result.stderr);
  const calls = setupCalls(setupSource);
  for (const lock of result.stdout.split('\0').filter(Boolean)) {
    const path = lock.replace(/Cargo\.lock$/, 'Cargo.toml');
    const manifest = path.includes('/') ? path : `./${path}`;
    assert.ok(calls.includes(`cargo fetch --locked --manifest-path ${manifest}\n`),
      `setup must fetch ${lock}`);
  }
});

// Exercise the real entry point under an isolated PATH, including the review path.
for (const review of [false, true]) {
  test(`Given several missing tools, when gate starts (review=${review}), then it names all before work`, () => {
    const result = runGate({ missing: ['gcc', 'node', 'python3'], review });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    for (const name of ['gcc', 'node', 'python3']) assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /== |unexpected cargo invocation|GATE GREEN/);
  });
}

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given no ${tool}, when the standalone ${folder} check runs, then it fails and names it`, () => {
    const script = new URL(`../../${folder}/gate.sh`, import.meta.url);
    const result = spawnSync('/bin/bash', [script.pathname], {
      encoding: 'utf8', timeout: 5000, env: { PATH: '/nonexistent' },
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
    assert.doesNotMatch(readFileSync(script, 'utf8'), /SKIPPED/);
  });
}

test('Given no Ruff, when its diagnostic collector runs, then the check fails and names it', () => {
  const python = spawnSync('/bin/sh', ['-c', 'command -v python3'], { encoding: 'utf8' });
  assert.equal(python.status, 0, python.stderr);
  const result = spawnSync(python.stdout.trim(), ['-I', '-c',
    'import pathlib, runpy; runpy.run_path("tools/lint/check_lints.py")["ruff_pairs"](pathlib.Path("."))'], {
    cwd: repoRoot, encoding: 'utf8', timeout: 5000, env: { PATH: '/nonexistent' },
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /MISSING TOOL: ruff/);
});
