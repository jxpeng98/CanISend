import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

test('registry installation retries only transient missing packages and stops after five minutes of sleeps', { skip: process.platform === 'win32' }, t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'canisend-npm-readback-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const script = fileURLToPath(new URL('install-registry.sh', import.meta.url));
  const calls = path.join(root, 'calls');
  fs.writeFileSync(path.join(root, 'sleep'), '#!/bin/sh\ntest "$1" = 15\n', { mode: 0o755 });
  fs.writeFileSync(path.join(root, 'npm'), `#!/bin/sh
test "$1" = install || exit 99
echo "$@" >> "$RUNNER_TEMP/calls"
if [ "$FAILURE" = transient ] && [ -f "$RUNNER_TEMP/retry" ]; then exit 0; fi
touch "$RUNNER_TEMP/retry"
if [ "$FAILURE" = transient ]; then FAILURE=E404; fi
echo "npm error code $FAILURE" >&2
exit 7
`, { mode: 0o755 });
  const install = failure => {
    fs.writeFileSync(calls, '');
    execFileSync('bash', [script, '1.0.0-beta.15'], {
      env: { PATH: root + path.delimiter + process.env.PATH, RUNNER_TEMP: root, FAILURE: failure },
      stdio: 'pipe',
    });
  };
  const attempts = () => fs.readFileSync(calls, 'utf8').trim().split('\n');
  install('transient');
  assert.equal(attempts().length, 2);
  for (const args of attempts()) assert.match(args, /^install --ignore-scripts .* canisend@1\.0\.0-beta\.15$/);
  for (const code of ['EINTEGRITY', 'E403', 'E404']) {
    assert.throws(() => install(code), error => error.status === 7 && error.stderr.toString().includes(code));
    assert.equal(attempts().length, code === 'E404' ? 21 : 1);
  }
});

test('pack one self-contained package for one platform, the release matrix, or Linux arm64', t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'canisend-npm-pack-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const targets = ['aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-unknown-linux-gnu', 'x86_64-unknown-linux-musl', 'x86_64-pc-windows-msvc', 'aarch64-unknown-linux-gnu'];
  const bundles = targets.map(target => {
    const directory = path.join(root, target);
    fs.mkdirSync(directory);
    for (const file of ['LICENSE', 'THIRD_PARTY_NOTICES.md', 'TYPST-ASSETS-LICENSE', 'TYPST-ASSETS-NOTICE', target.includes('windows') ? 'canisend.exe' : 'canisend']) {
      fs.writeFileSync(path.join(directory, file), 'isolated packaging fixture\n');
    }
    fs.writeFileSync(path.join(directory, 'TARGET'), target);
    fs.writeFileSync(path.join(directory, 'RELEASE.json'), JSON.stringify({ ok: true, data: { product: 'canisend', target, version: '1.0.0-beta.3', git_revision: 'fixture' } }));
    return directory;
  });
  for (const count of [1, 5, targets.length]) {
    if (count === 1) fs.writeFileSync(path.join(bundles[0], 'SOURCE.tar.gz'), 'source archive fixture');
    else fs.rmSync(path.join(bundles[0], 'SOURCE.tar.gz'), { force: true });
    const output = path.join(root, `packages-${count}`);
    execFileSync(process.execPath, [fileURLToPath(new URL('pack.mjs', import.meta.url)), output, ...bundles.slice(0, count)], {
      env: { ...process.env, npm_config_cache: path.join(root, 'cache'), npm_config_offline: 'true' },
      stdio: 'pipe',
    });
    const entry = JSON.parse(fs.readFileSync(path.join(output, 'canisend/package.json')));
    const report = JSON.parse(fs.readFileSync(path.join(output, 'packages.json')));
    assert.equal(entry.dependencies, undefined);
    assert.equal(entry.optionalDependencies, undefined);
    assert.equal(entry.scripts, undefined);
    assert.equal(report.complete, count >= 5);
    assert.deepEqual(report.archives, [`canisend-${entry.version}.tgz`]);
    assert.deepEqual(fs.readdirSync(output).sort(), ['canisend', `canisend-${entry.version}.tgz`, 'packages.json']);
    const platforms = ['darwin-arm64', 'darwin-x64', 'linux-x64-gnu', 'linux-x64-musl', 'win32-x64', 'linux-arm64-gnu'];
    for (const platform of platforms.slice(0, count)) {
      const native = path.join(output, 'canisend/native', platform);
      assert.equal(fs.readFileSync(path.join(native, platform.startsWith('win32') ? 'canisend.exe' : 'canisend'), 'utf8'), 'isolated packaging fixture\n');
      assert.equal(JSON.parse(fs.readFileSync(path.join(native, 'RELEASE.json'))).data.version, entry.version);
    }
    if (count === 1) {
      assert.deepEqual(entry.os, ['darwin']);
      assert.deepEqual(entry.cpu, ['arm64']);
      assert.equal(fs.readFileSync(path.join(output, 'canisend/SOURCE.tar.gz'), 'utf8'), 'source archive fixture');
      assert.ok(!fs.readFileSync(path.join(output, 'canisend/README.md'), 'utf8').includes('x86_64-unknown-linux-gnu'));
    } else {
      assert.equal(entry.os, undefined);
      assert.equal(entry.cpu, undefined);
      assert.equal(fs.existsSync(path.join(output, 'canisend/SOURCE.tar.gz')), false);
    }
  }
});
