import assert from 'node:assert/strict';
import test from 'node:test';
import {
  decodeQuery,
  inspectStyle,
  jsonToQuery,
  normalizeStyle,
  parseStyle,
  SchemaRegistry,
  validateStyle,
} from '../dist/index.js';

const ext = 'https://example.test/budgets/v1/schema.json';
const gray = { version: '3.0', renderer: { type: 'gray', bidx: [1] } };
const limit = { code: 'E_LIMIT' };

test('the normalized document fits the byte budget on its first read', () => {
  const style = {
    version: '3.0',
    renderer: { type: 'single_color', bidx: [1], color: '#ABCDEF' },
    extensions: [ext],
    vendor: '',
  };
  const room = 2 * 1024 * 1024 - Buffer.byteLength(JSON.stringify(style));
  style.vendor = 'x'.repeat(room - 2);
  const accepted = parseStyle(JSON.stringify(style));
  assert.equal(Buffer.byteLength(JSON.stringify(accepted)), 2 * 1024 * 1024);
  assert.deepEqual(parseStyle(JSON.stringify(accepted)), accepted);
  style.vendor += 'xx';
  assert.throws(() => parseStyle(JSON.stringify(style)), limit);
  assert.throws(() => normalizeStyle(style), limit);
  assert.throws(() => inspectStyle(style), limit);
});

test('color expansion across a large palette respects the byte budget', () => {
  const entries = Array.from({ length: 60_000 }, (_, value) => ({ value, color: '#ABCDEF' }));
  const style = {
    version: '3.0',
    renderer: { type: 'categorized', bidx: [1], color_mapping: { mode: 'exact', entries } },
  };
  const raw = JSON.stringify(style);
  assert.ok(Buffer.byteLength(raw) < 2 * 1024 * 1024);
  assert.throws(() => parseStyle(raw), limit);
  entries.length = 58_000;
  const accepted = parseStyle(JSON.stringify(style));
  assert.deepEqual(parseStyle(JSON.stringify(accepted)), accepted);
});

test('gamma.channels counts toward the full node budget', () => {
  const style = {
    ...gray,
    effects: { color_formula: [{ op: 'gamma', value: 1 }] },
    extensions: [ext],
    vendor: Array(300_000 - 15).fill(0),
  };
  const accepted = parseStyle(JSON.stringify(style));
  assert.equal(accepted.effects.color_formula[0].channels, 'r');
  assert.deepEqual(parseStyle(JSON.stringify(accepted)), accepted);
  for (let i = 0; i < 2; i++) {
    style.vendor.push(0);
    assert.throws(() => parseStyle(JSON.stringify(style)), limit);
  }
});

test('query fragments share a single document budget', () => {
  for (const n of [300_000 - 9, 300_000 - 8]) {
    const query =
      'version=3.0&type=gray&bidx=1&extensions=%5B%22' +
      ext +
      '%22%5D&extension_fields=%7B%22vendor%22%3A%5B' +
      '0%2C'.repeat(n - 1) +
      '0%5D%7D';
    assert.throws(() => decodeQuery(query), limit);
    const decode = () => decodeQuery(query, { maxQueryBytes: 3_000_000 });
    if (n === 300_000 - 9) {
      const accepted = decode();
      assert.deepEqual(parseStyle(JSON.stringify(accepted)), accepted);
    } else assert.throws(decode, limit);
  }
});

test('inspection and JSON binding check each representation once', (t) => {
  const check = t.mock.method(SchemaRegistry.prototype, 'check');
  for (const run of [
    () => inspectStyle(gray),
    () => validateStyle(gray),
    () => jsonToQuery(JSON.stringify(gray)),
  ]) {
    check.mock.resetCalls();
    run();
    assert.equal(check.mock.callCount(), 2);
  }
  assert.throws(() => jsonToQuery('{"version":"3.0","version":"3.0"}'), { code: 'E_JSON' });
  const incomplete = { ...gray, extensions: [ext] };
  inspectStyle(incomplete).unresolvedSchemas.length = 0;
  assert.deepEqual(inspectStyle(incomplete).unresolvedSchemas, [ext]);
});

test('the assembled query fits the byte budget before trimming expressions', () => {
  const limitBytes = 2 * 1024 * 1024;
  const empty = {
    version: '3.0',
    renderer: { type: 'gray', expression: 'b1' },
    extensions: [ext],
    vendor: '',
  };
  const padding = 'x'.repeat(limitBytes - Buffer.byteLength(JSON.stringify(empty)));
  const query =
    'version=3.0&type=gray&expression=b1&extensions=%5B%22' +
    ext +
    '%22%5D&extension_fields=%7B%22vendor%22%3A%22' +
    padding +
    '%22%7D';
  const options = { maxQueryBytes: 3_000_000 };
  const accepted = decodeQuery(query, options);
  assert.equal(Buffer.byteLength(JSON.stringify(accepted)), limitBytes);
  assert.throws(
    () => decodeQuery(query.replace('expression=b1', 'expression=%20b1'), options),
    limit,
  );
});
