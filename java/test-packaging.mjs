import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { delimiter } from 'node:path';
import test from 'node:test';

const jar = process.env.RICEMATH_JAVA_TEST_JAR ?? 'target/java/ricemath-cubic-eos.jar';
const env = { ...process.env };
for (const key of [
  'RICEMATH_CUBIC_EOS_LIB',
  'JAVA_TOOL_OPTIONS',
  'JDK_JAVA_OPTIONS',
  '_JAVA_OPTIONS',
  'LD_LIBRARY_PATH',
  'DYLD_LIBRARY_PATH',
]) {
  delete env[key];
}

function run(name, args = []) {
  const result = spawnSync(
    'java',
    [
      '--enable-native-access=ALL-UNNAMED',
      '-Djava.library.path=',
      '-cp',
      `${jar}${delimiter}target/java/test-classes`,
      `com.ricemath.cubiceos.${name}`,
      ...args,
    ],
    { env, encoding: 'utf8', timeout: 25_000, maxBuffer: 4 * 1024 * 1024 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${name}: ${result.stdout}\n${result.stderr}`);
  process.stdout.write(result.stdout);
}

test('Given a jar, when replayed without library overrides, then all fixture results agree', () => {
  run('ReplayTest', ['target/java/fixture_results.tsv', 'wasm/src/lib.rs']);
  run('ErrorTest');
});

test('Given bundled and missing platforms, when loaded, then cleanup and platform diagnostics pass', () => {
  run('LoaderTest');
});

test('Given the POM and Maven workflow, when checked offline, then metadata, pins and publish guards pass', () => {
  run('PackagingTest');
});
