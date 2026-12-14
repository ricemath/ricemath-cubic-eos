import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync('ada/gate.sh', 'utf8');
assert.match(readFileSync('tools/gate.sh', 'utf8'), /^source ada\/gate\.sh$/m);
const block = gate.split('# ADA GATE BEGIN\n')[1].split('# ADA GATE END')[0];
const harness = `
set -euo pipefail
step() { :; }
command() {
  if [ "$1" = -v ]; then
    case ",$AVAILABLE," in *",$2,"*) return 0;; *) return 1;; esac
  fi
  builtin command "$@"
}
nice() { shift 2; "$@"; }
gprbuild() { echo "BUILD $*"; return "$BUILD_STATUS"; }
gnatformat() { echo "FORMAT $*"; }
gnatcheck() { echo "CHECK $*"; }
gnatprove() { echo "PROVE $*"; }
gprls() { return "$AUNIT_STATUS"; }
timeout() { echo "TEST $*"; }
`;
function run(available, extra = {}) {
  return spawnSync('/bin/bash', ['-c', harness + block + '\necho "GATE GREEN"'], {
    encoding: 'utf8', timeout: 5000,
    env: { ...process.env, AVAILABLE: available.join(','),
      BUILD_STATUS: '0', AUNIT_STATUS: '0', ...extra },
  });
}
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];
test('Given no gprbuild, when Ada gate runs, then all five steps skip and end green', () => {
  const result = run(tools.filter((name) => name !== 'gprbuild'));
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split('\n'), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: AUnit', 'GATE GREEN',
  ]);
});
for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`Given no ${tool}, when Ada gate runs, then only that check skips`, () => {
    const result = run(tools.filter((name) => name !== tool));
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('SKIPPED:')),
      [`SKIPPED: ${tool}`]);
  });
}
test('Given no AUnit project, when Ada gate runs, then AUnit skips', () => {
  const result = run(tools, { AUNIT_STATUS: '1' });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /SKIPPED: AUnit/);
  assert.doesNotMatch(result.stdout, /^TEST /m);
});
test('Given a build failure, when Ada gate runs, then it stops', () => {
  const result = run(tools, { BUILD_STATUS: '7' });
  assert.equal(result.status, 7);
  assert.doesNotMatch(result.stdout, /GATE GREEN|SKIPPED:/);
});
test('Given installed Ada tools, when the gate runs, then all required checks run', () => {
  const result = run(tools);
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED:/);
  assert.match(result.stdout, /FORMAT --no-project --check/);
  assert.match(result.stdout, /CHECK .*gnatcheck.rules/);
  assert.match(result.stdout, /PROVE .*--level=2 --mode=silver/);
  assert.match(result.stdout, /TEST 60 target\/ada\/bin\/run_tests/);
});
test('Given public Rust constants, when Ada declarations are read, then values match', () => {
  const root = readFileSync('ada/src/ricemath_cubic_eos.ads', 'utf8');
  for (const [rustPath, rustName, adaName] of [
    ['src/mixing.rs', 'MIX_WORK', 'Mix_Work'],
    ['src/flash.rs', 'FLASH_WORK', 'Flash_Work'],
    ['src/batch.rs', 'CHUNK', 'Chunk'],
  ]) {
    const rust = readFileSync(rustPath, 'utf8');
    const value = rust.match(new RegExp(`pub const ${rustName}: usize = (\\d+);`))[1];
    assert.match(root, new RegExp(`${adaName}\\s*: constant Positive := ${value};`));
  }
  const rustGas = readFileSync('src/eos.rs', 'utf8')
    .match(/pub const GAS_CONSTANT: f64 = ([\d_.]+);/)[1];
  const adaGas = readFileSync('ada/src/ricemath_cubic_eos-numerics.ads', 'utf8')
    .match(/Gas_Constant_64\s*: constant Long_Float := ([\d_.]+);/)[1];
  assert.equal(adaGas.replaceAll('_', ''), rustGas.replaceAll('_', ''));
});
test('Given the gate after a run, when Ada files are read, then no build output is present', () => {
  const files = readdirSync('ada', { recursive: true, withFileTypes: true });
  for (const file of files.filter((entry) => entry.isFile())) {
    assert.match(file.name, /\.(?:ads|adb|gpr|toml|rules|mjs|sh)$/,
      `unexpected Ada build output: ${file.name}`);
  }
});
