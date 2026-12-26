declare const gameIdBrand: unique symbol;
declare const installationIdBrand: unique symbol;

export type GameId = string & { readonly [gameIdBrand]: true };
export type InstallationId = string & { readonly [installationIdBrand]: true };

const uuidPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/u;
const nilUuid = "00000000-0000-0000-0000-000000000000";

function isCanonicalId(value: unknown): value is string {
  return typeof value === "string" && value.length === 36 && uuidPattern.test(value) && value !== nilUuid;
}

export function parseGameId(value: unknown): GameId {
  if (!isCanonicalId(value)) {
    throw new TypeError("Invalid game ID");
  }
  return value as GameId;
}

export function parseInstallationId(value: unknown): InstallationId {
  if (!isCanonicalId(value)) {
    throw new TypeError("Invalid installation ID");
  }
  return value as InstallationId;
}

const capabilities = [
  "catalog.read",
  "launch.request",
  "storage.read",
  "storage.write",
  "network.request",
] as const;

export type ModuleCapability = typeof capabilities[number];

export interface ModuleManifest {
  readonly schemaVersion: 1;
  readonly id: string;
  readonly version: string;
  readonly minCoreVersion: string;
  readonly capabilities: readonly ModuleCapability[];
}

export type ManifestErrorCode =
  | "invalid_manifest"
  | "unsupported_schema_version"
  | "invalid_module_id"
  | "invalid_version"
  | "unknown_capability"
  | "duplicate_capability";

export class ManifestError extends Error {
  readonly code: ManifestErrorCode;

  constructor(code: ManifestErrorCode, message: string) {
    super(message);
    this.name = "ManifestError";
    this.code = code;
  }
}

const manifestFields = ["schemaVersion", "id", "version", "minCoreVersion", "capabilities"] as const;
const maxU32 = 4_294_967_295;
const moduleIdPattern = /^[a-z][a-z0-9]*(?:[-.][a-z0-9]+)*(?![\s\S])/u;
const versionSegmentPattern = /^(?:0|[1-9][0-9]{0,9})(?![\s\S])/u;

function isVersion(value: string): boolean {
  const segments = value.split(".");
  return segments.length === 3 && segments.every(
    (segment) => versionSegmentPattern.test(segment) && Number(segment) <= maxU32,
  );
}

function readDataProperty(object: object, key: PropertyKey): unknown {
  const descriptor = Object.getOwnPropertyDescriptor(object, key);
  if (!descriptor?.enumerable || !Object.hasOwn(descriptor, "value")) {
    throw new ManifestError("invalid_manifest", `Expected a JSON property for ${String(key)}`);
  }
  return descriptor.value;
}

function isCapability(value: string): value is ModuleCapability {
  return capabilities.some((capability) => capability === value);
}

/** Validates the manifest format. Capabilities in the result are declarations. */
export function parseModuleManifest(input: unknown): ModuleManifest {
  if (typeof input !== "object" || input === null || Array.isArray(input)) {
    throw new ManifestError("invalid_manifest", "Expected a manifest object");
  }
  const prototype = Object.getPrototypeOf(input);
  if (prototype !== Object.prototype && prototype !== null) {
    throw new ManifestError("invalid_manifest", "Expected a JSON object");
  }

  const schemaVersion = readDataProperty(input, "schemaVersion");
  if (typeof schemaVersion !== "number" || !Number.isInteger(schemaVersion) || schemaVersion < 0 || schemaVersion > maxU32) {
    throw new ManifestError("invalid_manifest", "Expected schemaVersion to be an unsigned 32-bit integer");
  }
  if (schemaVersion !== 1) {
    throw new ManifestError("unsupported_schema_version", `Unsupported manifest schema version ${schemaVersion}`);
  }

  for (const key of Reflect.ownKeys(input)) {
    if (!manifestFields.some((field) => field === key)) {
      throw new ManifestError("invalid_manifest", `Unknown manifest field ${String(key)}`);
    }
  }
  const id = readDataProperty(input, "id");
  const version = readDataProperty(input, "version");
  const minCoreVersion = readDataProperty(input, "minCoreVersion");
  const declaredCapabilities = readDataProperty(input, "capabilities");

  if (typeof id !== "string" || typeof version !== "string" ||
      typeof minCoreVersion !== "string" || !Array.isArray(declaredCapabilities)) {
    throw new ManifestError("invalid_manifest", "Invalid manifest field type");
  }
  if (Reflect.ownKeys(declaredCapabilities).length !== declaredCapabilities.length + 1) {
    throw new ManifestError("invalid_manifest", "Expected a JSON array of capabilities");
  }
  const names: string[] = [];
  for (let index = 0; index < declaredCapabilities.length; index += 1) {
    const value = readDataProperty(declaredCapabilities, index);
    if (typeof value !== "string") {
      throw new ManifestError("invalid_manifest", "Expected a capability string");
    }
    names.push(value);
  }

  if (!moduleIdPattern.test(id)) {
    throw new ManifestError("invalid_module_id", "Invalid module ID");
  }
  if (!isVersion(version) || !isVersion(minCoreVersion)) {
    throw new ManifestError("invalid_version", "Expected canonical X.Y.Z versions");
  }

  const parsedCapabilities = new Set<ModuleCapability>();
  for (const name of names) {
    if (!isCapability(name)) {
      throw new ManifestError("unknown_capability", `Unknown capability ${name}`);
    }
    if (parsedCapabilities.has(name)) {
      throw new ManifestError("duplicate_capability", `Duplicate capability ${name}`);
    }
    parsedCapabilities.add(name);
  }

  return { schemaVersion, id, version, minCoreVersion, capabilities: [...parsedCapabilities] };
}

export function deserializeModuleManifest(json: string): ModuleManifest {
  let input: unknown;
  try {
    input = JSON.parse(json);
  } catch {
    throw new ManifestError("invalid_manifest", "Invalid JSON");
  }
  return parseModuleManifest(input);
}

export function serializeModuleManifest(manifest: ModuleManifest): string {
  return JSON.stringify(parseModuleManifest(manifest));
}
