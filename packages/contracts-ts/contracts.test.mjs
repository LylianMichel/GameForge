import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import {
  deserializeModuleManifest,
  ManifestError,
  parseGameId,
  parseInstallationId,
  parseModuleManifest,
  serializeModuleManifest,
} from "./index.ts";

const fixtures = JSON.parse(readFileSync(
  new URL("../../tests/fixtures/module-manifests.json", import.meta.url),
  "utf8",
));

for (const { name, input, expectedError } of fixtures.cases) {
  test(`manifest fixture: ${name}`, () => {
    const json = JSON.stringify(input);
    if (expectedError !== undefined) {
      const expected = { name: "ManifestError", code: expectedError };
      assert.throws(() => parseModuleManifest(input), expected);
      assert.throws(() => deserializeModuleManifest(json), expected);
    } else {
      const manifest = parseModuleManifest(input);
      assert.deepEqual(manifest, input);
      assert.deepEqual(deserializeModuleManifest(json), manifest);
      assert.deepEqual(deserializeModuleManifest(serializeModuleManifest(manifest)), manifest);
    }
  });
}

test("malformed JSON, non-JSON objects and accessors are rejected", () => {
  const expected = { name: "ManifestError", code: "invalid_manifest" };
  assert.throws(() => deserializeModuleManifest("{"), expected);
  assert.throws(() => parseModuleManifest(new Map()), expected);
  assert.throws(() => parseModuleManifest({
    get schemaVersion() {
      assert.fail("Accessors must not be evaluated");
    },
  }), expected);
  assert.throws(() => serializeModuleManifest({ schemaVersion: 1 }), ManifestError);
});

test("schemaVersion respects JSON number rounding at the v1 boundary", () => {
  const json = (version) => `{
    "schemaVersion": ${version}, "id": "retro-forge", "version": "0.1.0",
    "minCoreVersion": "0.0.0", "capabilities": []
  }`;
  assert.equal(deserializeModuleManifest(json("1.00000000000000009")).schemaVersion, 1);
  assert.throws(() => deserializeModuleManifest(json("0.99999999999999994")), {
    name: "ManifestError",
    code: "invalid_manifest",
  });
});

for (const parseId of [parseGameId, parseInstallationId]) {
  test(`${parseId.name} accepts only canonical non-nil UUIDs`, () => {
    const id = "550e8400-e29b-41d4-a716-446655440000";
    assert.equal(parseId(id), id);
    for (const invalid of [
      null,
      42,
      "00000000-0000-0000-0000-000000000000",
      id.toUpperCase(),
      id.replaceAll("-", ""),
      `{${id}}`,
      `urn:uuid:${id}`,
      `${id}\n`,
      `${id.slice(0, -1)}g`,
    ]) {
      assert.throws(() => parseId(invalid), TypeError);
    }
  });
}
