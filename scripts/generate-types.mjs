import { compile } from 'json-schema-to-typescript';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const schema = JSON.parse(
  await readFile(new URL('../spec/v3/raster-style-v3.schema.json', import.meta.url), 'utf8'),
  (_key, value) => {
    // This generator expects draft-07 tuples. Adapt only its in-memory schema.
    if (value && typeof value === 'object' && Array.isArray(value.prefixItems)) {
      const { prefixItems, items, ...rest } = value;
      return { ...rest, items: prefixItems, additionalItems: items ?? true };
    }
    return value;
  },
);
schema.title = 'RasterStyle';
// The generator drops sibling properties next to allOf. Keep the common
// channel inputs in an explicit intersection with the renderer variants.
const renderer = schema.properties.renderer;
const variants = renderer.allOf.find((rule) => rule.oneOf?.every((item) => item.properties?.type));
const inputs = Object.fromEntries(
  Object.entries(renderer.properties).filter(([key]) =>
    variants.oneOf.every((item) => !Object.hasOwn(item.properties, key)),
  ),
);
schema.properties.renderer = {
  allOf: [{ type: 'object', properties: inputs, additionalProperties: false }, variants],
};
// Exact declared schema identities determine extension types. A third-party
// schema may use the same top-level names as an official extension.
schema.additionalProperties = true;
delete schema.if;
delete schema.else;
delete schema.not;
const output = await compile(schema, 'RasterStyle', {
  bannerComment:
    '/** Generated from the Raster Style v3 core JSON Schema. Run pnpm generate; do not edit. */',
  maxItems: -1,
  additionalProperties: false,
  style: { singleQuote: true, printWidth: 100 },
});
const target = new URL('../packages/typescript/src/generated/types.ts', import.meta.url);
if (process.argv.includes('--check')) {
  if ((await readFile(target, 'utf8')) !== output)
    throw new Error('Generated TypeScript types are stale.');
} else {
  await writeFile(target, output);
}
console.log(`TypeScript types: ${fileURLToPath(target)}`);
