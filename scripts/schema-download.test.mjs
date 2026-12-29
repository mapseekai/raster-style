import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, rename, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { readSchemaResponse } from './schema-download.mjs';

function streamed(chunks, headers = {}) {
  let pulls = 0;
  let cancelled = false;
  const response = new Response(
    new ReadableStream(
      {
        pull(controller) {
          if (pulls < chunks.length) controller.enqueue(chunks[pulls++]);
          else controller.close();
        },
        cancel() {
          cancelled = true;
        },
      },
      { highWaterMark: 0 },
    ),
    { headers },
  );
  return { response, pulls: () => pulls, cancelled: () => cancelled };
}

test('reads an exact-size response and preserves bytes', async () => {
  const source = streamed([Uint8Array.of(1, 2), Uint8Array.of(3, 4)], { 'content-length': '4' });
  assert.deepEqual(await readSchemaResponse(source.response, 4), Uint8Array.of(1, 2, 3, 4));
  assert.equal(source.cancelled(), false);
});

test('cancels an oversized declared body before reading', async () => {
  const source = streamed([new Uint8Array(8)], { 'content-length': '8' });
  await assert.rejects(readSchemaResponse(source.response, 4), /exceeds verification budget/);
  assert.equal(source.pulls(), 0);
  assert.equal(source.cancelled(), true);
});

test('cancels chunked data at first overflow instead of buffering the whole response', async () => {
  const source = streamed(Array.from({ length: 8 }, () => new Uint8Array(512 * 1024)));
  await assert.rejects(readSchemaResponse(source.response), /exceeds verification budget/);
  assert.equal(source.pulls(), 5);
  assert.equal(source.cancelled(), true);
});

test('checks actual bytes even when content-length understates the body', async () => {
  const source = streamed([new Uint8Array(3), new Uint8Array(3), new Uint8Array(3)], {
    'content-length': '1',
  });
  await assert.rejects(readSchemaResponse(source.response, 4), /exceeds verification budget/);
  assert.equal(source.pulls(), 2);
  assert.equal(source.cancelled(), true);
});

test('applies the limit to decoded bytes of a compressed response', async () => {
  const source = streamed([Uint8Array.of(1, 2)], {
    'content-length': '50',
    'content-encoding': 'gzip',
  });
  assert.deepEqual(await readSchemaResponse(source.response, 2), Uint8Array.of(1, 2));
});

test('propagates stream failures and releases the reader', async () => {
  const failure = new Error('stream interrupted');
  const body = new ReadableStream({
    pull(controller) {
      controller.error(failure);
    },
  });
  await assert.rejects(readSchemaResponse(new Response(body)), /stream interrupted/);
  assert.equal(body.locked, false);
});

test('supports empty responses and zero-size budgets', async () => {
  assert.deepEqual(await readSchemaResponse(new Response(null), 0), new Uint8Array());
  const source = streamed([Uint8Array.of(1)]);
  await assert.rejects(readSchemaResponse(source.response, 0), /exceeds verification budget/);
  assert.equal(source.cancelled(), true);
});

test('checks even a single oversized response chunk before retaining it', async () => {
  const source = streamed([new Uint8Array(10), Uint8Array.of(1)]);
  await assert.rejects(readSchemaResponse(source.response, 4), /exceeds verification budget/);
  assert.equal(source.pulls(), 1);
  assert.equal(source.cancelled(), true);
});

test('a first publication must fit the next verification, including an HTTP 404', async (t) => {
  const root = await mkdtemp(join(tmpdir(), 'raster-schema-site-'));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, 'scripts'));
  for (const name of ['build-site.mjs', 'schema-download.mjs']) {
    await copyFile(new URL(name, import.meta.url), join(root, 'scripts', name));
  }
  const core = 'spec/v3/raster-style-v3.schema.json';
  async function schema(path, size) {
    const json = JSON.stringify({
      $id: 'https://mapseekai.github.io/raster-style/' + path,
      $schema: 'https://json-schema.org/draft/2020-12/schema',
    });
    const target = join(root, path);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, json.padEnd(size, ' '));
  }
  for (const name of ['tile', 'mosaic'])
    await schema('extensions/raster/' + name + '/v1.0.0/schema.json');
  // Save the first build as the published site and serve it entirely offline.
  await writeFile(
    join(root, 'fetch.mjs'),
    `
    import { readFile } from 'node:fs/promises';
    globalThis.fetch = async (url) => {
      if (process.argv.includes('--first')) return new Response(null, {status:404});
      const path = new URL(url).pathname.slice('/raster-style/'.length);
      return new Response(await readFile('published/' + path));
    };
  `,
  );
  const verify = (...args) =>
    spawnSync(
      process.execPath,
      ['--import', './fetch.mjs', 'scripts/build-site.mjs', '--verify-published', ...args],
      { cwd: root, encoding: 'utf8' },
    );
  const limit = 2 * 1024 * 1024;
  await schema(core, limit);
  const first = verify('--first');
  assert.equal(first.status, 0, first.stderr);
  assert.match(first.stdout, /HTTP 404/);
  await rename(join(root, '.build/site'), join(root, 'published'));
  const next = verify();
  assert.equal(next.status, 0, next.stderr);
  assert.match(next.stdout, /Verified published content/);
  await schema(core, limit + 1);
  const oversized = verify('--first');
  assert.notEqual(oversized.status, 0);
  assert.match(oversized.stderr, /exceeds verification budget/);
});
