import type { NativeColormap, RasterStyle } from '../src/generated/types.js';

type Statistics = NonNullable<RasterStyle['statistics']>;

const exact: Statistics = { scope: 'dataset', accuracy: 'exact', ref: 'stats-1' };
const sample: Statistics = { scope: 'mosaic', accuracy: 'sample', sample_size: 1000 };
const defaultSample: Statistics = { scope: 'viewport', accuracy: 'sample' };
// @ts-expect-error Exact statistics cannot specify a sampling budget.
const invalidExact: Statistics = { scope: 'dataset', accuracy: 'exact', sample_size: 1 };
// @ts-expect-error A snapshot reference requires scope and accuracy assertions.
const invalidReference: Statistics = { ref: 'stats-1' };
// @ts-expect-error Schema generation must not widen statistics to arbitrary keys.
const unknownField: Statistics = { scope: 'dataset', accuracy: 'exact', unexpected: true };

const intervals: NativeColormap = [
  [
    [0, 10],
    [255, 0, 0, 255],
  ],
];
const intervalColormap: RasterStyle = {
  version: '3.0',
  renderer: { type: 'pseudocolor', bidx: [1], colormap: intervals },
};
const exactColormap: RasterStyle = {
  version: '3.0',
  renderer: { type: 'categorized', bidx: [1], colormap: { '1': [255, 0, 0, 255] } },
};
const invalidCategoricalIntervals: RasterStyle = {
  version: '3.0',
  // @ts-expect-error Categorized colormaps require exact values, not intervals.
  renderer: { type: 'categorized', bidx: [1], colormap: intervals },
};

void [
  exact,
  sample,
  defaultSample,
  invalidExact,
  invalidReference,
  unknownField,
  intervalColormap,
  exactColormap,
  invalidCategoricalIntervals,
];

const extended: RasterStyle = {
  version: '3.0',
  extensions: ['https://example.test/custom/v1.0.0/schema.json'],
  renderer: { type: 'gray', bidx: [1] },
  unrelated: { arbitrary: [null, true, 3] },
};
const official: RasterStyle = {
  version: '3.0',
  extensions: [
    'https://mapseekai.github.io/raster-style/extensions/raster/tile/v1.0.0/schema.json',
  ],
  renderer: { type: 'gray', bidx: [1] },
  'raster:tile': { format: 'webp', tilesize: 512, quality: 85 },
};
const rejectedVersion: RasterStyle = {
  // @ts-expect-error Only protocol 3.0 is accepted.
  version: '2.0',
  renderer: { type: 'gray', bidx: [1] },
};
void [extended, official, rejectedVersion];

const thirdParty: RasterStyle = {
  ...extended,
  'raster:tile': 'opaque',
  'raster:mosaic': 'opaque',
};

// @ts-expect-error Field spelling alone cannot establish a Tile object.
const tileObject: object = thirdParty['raster:tile'];
// @ts-expect-error A third-party mosaic field is also unknown until narrowed.
const mosaicObject: object = thirdParty['raster:mosaic'];
const band: number | undefined = extended.renderer.bidx?.[0];
const expression: string | undefined = extended.renderer.expression;
const language: 'raster-expr/1' | undefined = extended.renderer.language;
const indexName: string | undefined = extended.renderer.index?.name;
// @ts-expect-error Band indices must be numbers.
const badBands: RasterStyle['renderer'] = { type: 'gray', bidx: ['1'] };
// @ts-expect-error Expressions must be text.
const badExpression: RasterStyle['renderer'] = { type: 'gray', expression: 1 };
// @ts-expect-error A gray renderer does not take a single-color property.
const badGray: RasterStyle['renderer'] = { type: 'gray', bidx: [1], color: '#123456' };
void [
  tileObject,
  mosaicObject,
  band,
  expression,
  language,
  indexName,
  badBands,
  badExpression,
  badGray,
];
