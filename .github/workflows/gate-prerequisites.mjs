import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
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
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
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
  assert.equal(skips.length, 6);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present|setuptools or wheel is not installed)/);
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

test('Given CI workflow, when inspected, then push and pull requests run the prepared gate', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  assert.match(workflow, /node-version: '22\.22\.1'/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  const actions = [...workflow.matchAll(/uses: (\S+)(.*)/g)];
  assert.equal(actions.length, 3);
  for (const [, action, tag] of actions) {
    assert.match(action, /^actions\/(checkout|setup-node|setup-go)@[a-f0-9]{40}$/);
    assert.match(tag, /^ # v\d+\.\d+\.\d+$/);
  }
  const commands = [
    'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    'rustup default 1.100.1',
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
  assert.doesNotMatch(workflow, /dtolnay/);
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
    assert.match(tag, /^ # (v\d+\.\d+\.\d+|stable)$/);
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

// Execute only command stubs. The setup must supply every offline prerequisite.
function setupCalls(source) {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    const trace = join(root, 'calls');
    for (const name of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
      writeFileSync(join(bin, name), `#!/bin/bash\nprintf '%s' ${quote(name)} >> ${quote(trace)}\nprintf ' %s' "$@" >> ${quote(trace)}\nprintf '\\n' >> ${quote(trace)}\n`, { mode: 0o755 });
    }
    const script = join(root, 'setup.sh');
    // Keep the real working directory. No stub must install or fetch a package.
    writeFileSync(script, source.replace(/^cd .*$/m, ''));
    const result = spawnSync('/bin/bash', [script], {
      encoding: 'utf8', timeout: 5000, env: { HOME: root, PATH: bin },
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return readFileSync(trace, 'utf8');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

// System tools use the fixed Ubuntu archive snapshot. Other tools use exact releases.
const aptTools = {
  'c++': 'build-essential', cc: 'build-essential', gcc: 'build-essential',
  'g++': 'build-essential', nm: 'binutils', 'clang-tidy': 'clang-tidy',
  cppcheck: 'cppcheck', cobc: 'gnucobol', mkoctfile: 'octave-dev', octave: 'octave',
  perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', wine: 'wine',
  'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  'qemu-aarch64': 'qemu-user', 'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu',
};
const npmTools = {
  tsc: 'typescript@5.9.3', eslint: 'eslint@9.39.1', prettier: 'prettier@3.6.2',
  '@types/node': '@types/node@22.19.1', 'typescript-eslint': 'typescript-eslint@8.48.1',
};
const goTools = {
  gofumpt: 'mvdan.cc/gofumpt@v0.8.0', goimports: 'golang.org/x/tools/cmd/goimports@v0.31.0',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
};
const pythonTools = {
  ruff: 'ruff==0.17.6', mh_lint: 'miss_hit==0.9.44',
  mh_metric: 'miss_hit==0.9.44', mh_style: 'miss_hit==0.9.44',
};
const perlModules = { 'FFI::Platypus': 'libffi-platypus-perl', 'Test2::V0': 'libtest2-suite-perl' };
// Ubuntu 24.04 supplies Perl (including POD and prove), Python, and shell utilities.
const runnerTools = ['perl', 'podchecker', 'prove', 'python3'];
const workflowTools = ['cargo', 'rustup', 'node', 'go'];

function checkSetup(calls, gateSource = gate) {
  const lines = calls.trim().split('\n');
  function installed(name, prefix, argument) {
    assert.ok(lines.some((line) => line.startsWith(prefix) && line.split(' ').includes(argument)),
      `setup must install ${name} (${argument})`);
  }
  for (const [name, argument] of Object.entries(aptTools)) {
    installed(name, 'sudo apt-get --snapshot 20261201T000000Z install -y ', argument);
  }
  for (const [name, argument] of Object.entries(perlModules)) {
    installed(name, 'sudo apt-get --snapshot 20261201T000000Z install -y ', argument);
  }
  for (const [name, argument] of Object.entries(npmTools)) installed(name, 'npm install ', argument);
  for (const [name, argument] of Object.entries(goTools)) installed(name, 'go install ', argument);
  for (const [name, argument] of Object.entries(pythonTools)) installed(name, 'python3 -m pip install ', argument);
  const declaredTools = gateSource.match(/for tool in ([\s\S]*?); do\n  require_tool/);
  assert.ok(declaredTools, 'gate must declare its required tools');
  const covered = new Set([...Object.keys(aptTools), ...Object.keys(npmTools),
    ...Object.keys(goTools), ...Object.keys(pythonTools), ...runnerTools, ...workflowTools]);
  for (const name of declaredTools[1].replaceAll('\\', '').trim().split(/\s+/)) {
    assert.ok(covered.has(name), `setup has no provider for ${name}`);
  }
  for (const requirement of [
    'setuptools==78.1.1', 'wheel==0.46.3', 'pip==25.1.1',
    'ruff==0.17.6', 'pytest==9.2.0', 'miss_hit==0.9.44',
    'python3-venv', 'python3-dev', 'python3-pip',
  ]) {
    assert.ok(calls.split('\n').some((line) => line.split(' ').includes(requirement)),
      `setup must install ${requirement}`);
  }
  for (const target of targets) {
    assert.ok(calls.split('\n').some((line) => line.startsWith('rustup target add ') && line.split(' ').includes(target)),
      `setup must install ${target}`);
  }
  for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    assert.ok(calls.includes(`cargo fetch --locked --manifest-path ${manifest}\n`),
      `setup must fetch ${manifest.replace('Cargo.toml', 'Cargo.lock')}`);
  }
}

const setupSource = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
test('Given the Python build and offline lockfiles, when setup runs, then prerequisites are installed', () => {
  checkSetup(setupCalls(setupSource));
});

for (const argument of [
  ...new Set(Object.values(aptTools)), ...Object.values(perlModules),
  ...Object.values(npmTools), ...Object.values(goTools),
  ...new Set(Object.values(pythonTools)), 'setuptools==78.1.1', 'wheel==0.46.3',
  'pip==25.1.1', 'python3-venv', 'python3-dev', 'python3-pip', ...targets,
]) {
  test(`Given setup without ${argument}, when checked, then it fails and names the tool`, () => {
    const calls = setupCalls(setupSource.replaceAll(argument, 'removed-prerequisite'));
    assert.throws(() => checkSetup(calls), (error) => {
      assert.ok(error.message.includes(argument), error.message);
      return true;
    });
  });
}
for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
  test(`Given setup without ${manifest}, when checked, then it names the lockfile`, () => {
    const calls = setupCalls(setupSource.replace(`cargo fetch --locked --manifest-path ${manifest}`, ':'));
    assert.throws(() => checkSetup(calls), new RegExp(manifest.replace('Cargo.toml', 'Cargo.lock')));
  });
}
test('Given a new required gate tool, when setup has no provider, then it fails and names the tool', () => {
  const changedGate = gate.replace('for tool in c++', 'for tool in new-gate-tool c++');
  assert.throws(() => checkSetup(setupCalls(setupSource), changedGate), /setup has no provider for new-gate-tool/);
});

test('Given system packages, when setup runs, then update and install use the same fixed snapshot', () => {
  const calls = setupCalls(setupSource);
  assert.match(calls, /^sudo apt-get --snapshot 20261201T000000Z update$/m);
  assert.match(calls, /^sudo apt-get --snapshot 20261201T000000Z install -y /m);
});

for (const file of ['ci.yml']) {
  test(`Given ${file}, when inspected, then setup follows fixed Rust, Node and Go installs`, () => {
    const workflow = readFileSync(new URL(file, import.meta.url), 'utf8');
    const setup = workflow.indexOf('bash .github/workflows/gate-setup.sh');
    assert.ok(setup > 0);
    const prepared = workflow.slice(0, setup);
    assert.match(prepared, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
    assert.match(prepared, /rustup default 1\.100\.1/);
    assert.match(prepared, /node-version: '22\.22\.1'/);
    assert.match(prepared, /go-version: '1\.26\.11'/);
    assert.doesNotMatch(prepared, /secrets\./);
  });
}

test('Given tracked Rust lockfiles, when setup runs, then each has a locked fetch', () => {
  const result = spawnSync('git', ['ls-files', '-z', '--', '*Cargo.lock'], {
    cwd: repoRoot, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 0, result.stderr);
  const calls = setupCalls(setupSource);
  for (const lock of result.stdout.split('\0').filter(Boolean)) {
    const manifest = lock.replace(/Cargo\.lock$/, 'Cargo.toml');
    assert.ok(calls.includes(`cargo fetch --locked --manifest-path ${manifest}\n`),
      `setup must fetch ${lock}`);
  }
});
