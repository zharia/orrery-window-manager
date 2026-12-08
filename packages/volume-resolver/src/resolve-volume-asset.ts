import { createHash, randomUUID } from "node:crypto";
import { constants as fsConstants, createReadStream, createWriteStream } from "node:fs";
import { mkdir, mkdtemp, open, realpath, rm, stat } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import type { VolumeAssetDescriptor } from "@orrery/contracts";

export interface VolumeResolverOptions {
  readonly assetRoot: string;
  readonly stagingRoot: string;
  readonly maxBytes: number;
  readonly signal?: AbortSignal;
}
export interface VerifiedVolumeAsset {
  readonly path: string;
  readonly bytes: number;
  readonly sha256: string;
  /** Caller owns the staged file and must dispose it after native decode. */
  dispose(): Promise<void>;
}
export type VolumeResolveFailureCode =
  | "invalid-options" | "invalid-asset-uri" | "asset-outside-root"
  | "asset-not-regular-file" | "asset-size-limit" | "asset-empty"
  | "asset-digest-mismatch" | "aborted" | "io-error";

export class VolumeResolveError extends Error {
  constructor(readonly code: VolumeResolveFailureCode, message: string, options?: ErrorOptions) {
    super(message, options);
    this.name = "VolumeResolveError";
  }
}
function fail(code: VolumeResolveFailureCode, message: string, cause?: unknown): never {
  throw new VolumeResolveError(code, message, cause === undefined ? undefined : { cause });
}
function validateOptions(options: VolumeResolverOptions): void {
  if (!Number.isSafeInteger(options.maxBytes) || options.maxBytes <= 0) {
    fail("invalid-options", "maxBytes must be a positive safe integer");
  }
}
function decodeResolverUri(uri: string): string[] {
  if (typeof uri !== "string" || uri.length === 0 || uri.length > 2048
    || uri.startsWith("/") || uri.includes("\\") || uri.includes("?") || uri.includes("#")
    || /^[A-Za-z][A-Za-z0-9+.-]*:/.test(uri)) {
    fail("invalid-asset-uri", "Volume asset URI must be a resolver-relative POSIX path");
  }
  const segments = uri.split("/");
  if (segments.some(segment => segment.length === 0)) {
    fail("invalid-asset-uri", "Empty path segments are not allowed");
  }
  try {
    return segments.map(segment => {
      const decoded = decodeURIComponent(segment);
      if (decoded === "." || decoded === ".." || decoded.includes("/") || decoded.includes("\\")
        || /[\u0000-\u001f\u007f]/.test(decoded)) {
        fail("invalid-asset-uri", "Decoded traversal or separator in asset URI");
      }
      return decoded;
    });
  } catch (error) {
    if (error instanceof VolumeResolveError) throw error;
    fail("invalid-asset-uri", "Malformed percent encoding in asset URI", error);
  }
}
function assertWithinRoot(root: string, candidate: string): void {
  const rel = relative(root, candidate);
  if (rel === "" || rel === ".." || rel.startsWith(".." + sep) || isAbsolute(rel)) {
    fail("asset-outside-root", "Resolved asset is not beneath the configured asset root");
  }
}

/**
 * Stream a resolver-relative asset to a private staging file while enforcing
 * size and SHA-256. Native decoding must only begin after this function returns.
 * The caller must dispose the staged file after decoding.
 */
export async function resolveVerifiedVolumeAsset(
  descriptor: VolumeAssetDescriptor,
  options: VolumeResolverOptions,
): Promise<VerifiedVolumeAsset> {
  validateOptions(options);
  if (options.signal?.aborted) fail("aborted", "Volume asset resolution was cancelled");

  let stagingDirectory: string | undefined;
  let source: ReturnType<typeof createReadStream> | undefined;
  try {
    const root = await realpath(resolve(options.assetRoot));
    const segments = decodeResolverUri(descriptor.assetUri);
    const lexicalPath = resolve(root, ...segments);
    assertWithinRoot(root, lexicalPath);
    const resolvedPath = await realpath(lexicalPath);
    assertWithinRoot(root, resolvedPath);

    const resolvedStat = await stat(resolvedPath);
    if (!resolvedStat.isFile()) fail("asset-not-regular-file", "Volume asset must be a regular file");
    if (resolvedStat.size > options.maxBytes) fail("asset-size-limit", "Volume asset exceeds byte limit");

    const sourceHandle = await open(resolvedPath, fsConstants.O_RDONLY | (fsConstants.O_NOFOLLOW ?? 0));
    const openedStat = await sourceHandle.stat();
    if (!openedStat.isFile()) {
      await sourceHandle.close();
      fail("asset-not-regular-file", "Opened volume asset is not a regular file");
    }
    if (openedStat.size > options.maxBytes) {
      await sourceHandle.close();
      fail("asset-size-limit", "Opened volume asset exceeds byte limit");
    }
    source = createReadStream(resolvedPath, { fd: sourceHandle.fd, autoClose: true });

    await mkdir(resolve(options.stagingRoot), { recursive: true });
    stagingDirectory = await mkdtemp(resolve(options.stagingRoot, "orrery-volume-"));
    const stagedPath = resolve(stagingDirectory, randomUUID() + ".vdb");
    const digest = createHash("sha256");
    let bytes = 0;
    const meter = new Transform({
      transform(chunk: Buffer, _encoding, callback) {
        bytes += chunk.byteLength;
        if (bytes > options.maxBytes) {
          callback(new VolumeResolveError("asset-size-limit", "Volume asset exceeded byte limit while streaming"));
          return;
        }
        digest.update(chunk);
        callback(null, chunk);
      },
    });
    await pipeline(source, meter, createWriteStream(stagedPath, { flags: "wx" }),
      options.signal ? { signal: options.signal } : {});

    if (bytes === 0) fail("asset-empty", "Volume asset is empty");
    const actualDigest = digest.digest("hex");
    if (actualDigest !== descriptor.assetSha256) {
      fail("asset-digest-mismatch", "Volume asset SHA-256 does not match the descriptor");
    }
    const ownedDirectory = stagingDirectory;
    return {
      path: stagedPath,
      bytes,
      sha256: actualDigest,
      async dispose() {
        await rm(ownedDirectory, { recursive: true, force: true });
      },
    };
  } catch (error) {
    source?.destroy();
    if (stagingDirectory) await rm(stagingDirectory, { recursive: true, force: true }).catch(() => undefined);
    if (options.signal?.aborted || (error instanceof Error && error.name === "AbortError")) {
      fail("aborted", "Volume asset resolution was cancelled", error);
    }
    if (error instanceof VolumeResolveError) throw error;
    fail("io-error", "Unable to resolve and verify volume asset", error);
  }
}
