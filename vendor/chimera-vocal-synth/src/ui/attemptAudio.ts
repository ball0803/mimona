/**
 * The attempt's samples, over the bridge.
 *
 * WHY BASE64 AND NOT NUMBERS: the samples are a stream of 32-bit floats, and the bridge between
 * the frontend and the Rust core carries JSON. A JSON array of floats is eight times the size of
 * the samples themselves and takes a parser a moment per sample; the samples are base64 of their
 * own bytes, which is a third again, and needs no parsing at all — the engine reads the bytes and
 * casts them.
 *
 * THE BYTES ARE LITTLE-ENDIAN, EXPLICITLY: the bytes are written with the DataView, so the
 * encoding does not depend on the machine's byte order. The engine reads them the same way.
 *
 * THE BASE64 IS BUILT IN CHUNKS: `String.fromCharCode` is given at most 0x8000 bytes at a time.
 * A minute of speech is close to twelve million bytes, and spreading that many arguments over one
 * call would blow the call stack.
 */

/** How many bytes are turned into characters at a time. */
const CHUNK = 0x8000;

/**
 * The samples as base64: their bytes, little-endian.
 *
 * The round trip is exact: the same samples come back, bit for bit, from `decodeBase64`.
 */
export function encodeBase64(samples: Float32Array): string {
  const bytes = new Uint8Array(samples.length * 4);
  const view = new DataView(bytes.buffer);
  for (let i = 0; i < samples.length; i++) view.setFloat32(i * 4, samples[i] ?? 0, true);

  let binary = "";
  for (let i = 0; i < bytes.length; i += CHUNK) {
    const chunk = bytes.subarray(i, Math.min(i + CHUNK, bytes.length));
    binary += String.fromCharCode.apply(null, Array.from(chunk));
  }
  return btoa(binary);
}

/**
 * The samples from base64: the bytes, little-endian, read back as floats.
 *
 * An empty string is an empty capture, not an error.
 */
export function decodeBase64(text: string): Float32Array {
  if (!text.length) return new Float32Array(0);
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  const count = Math.floor(bytes.length / 4);
  const view = new DataView(bytes.buffer);
  const out = new Float32Array(count);
  for (let i = 0; i < count; i++) out[i] = view.getFloat32(i * 4, true);
  return out;
}
