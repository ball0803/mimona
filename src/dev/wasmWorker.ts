/**
 * The engine, in a worker.
 *
 * WHY A WORKER: the drill's engine renders audio, and a render is slow — a held phone is a second
 * of voice through a simulated airway, and it takes the best part of a second to compute. The
 * browser's JavaScript thread is also the thread that draws the drill, so a render there is a
 * frozen page: the drill stops answering the hand until the voice is ready.
 *
 * THE APP HAS THE SAME SHAPE, WITHOUT A WORKER: the Tauri crate renders in Rust, on the thread
 * that answers the IPC message, and the webview's own thread never waits for it. The worker is how
 * the browser gets that same shape — the engine answers the drill, and the page keeps drawing.
 *
 * THE DICTIONARY IS INFLATED HERE, not on the page: it is ~3.3 MB of text once the gzip is
 * undone, and the page's thread has no business carrying it.
 *
 * THE ANSWER IS THE MODULE'S OWN BYTES: the request goes in as JSON text, the module answers in
 * its result buffer, and the bytes are handed back as they are — the client parses them exactly
 * as it parses the module's memory in any other host.
 */

/** The wasm module's exports: the C ABI the adapter speaks. */
interface DrillExports {
  memory: WebAssembly.Memory;
  drill_alloc(size: number): number;
  drill_free(ptr: number, size: number): void;
  drill_call(ptr: number, len: number): number;
  drill_result_ptr(): number;
  drill_result_len(): number;
}

/**
 * The worker's own globals.
 *
 * WHY NOT `DedicatedWorkerGlobalScope`: the `WebWorker` lib and the `DOM` lib cannot both be in
 * one program — they declare the same names differently — and the app's program is a DOM one. So
 * the two globals the worker actually has are declared here, and nothing else is assumed.
 */
interface WorkerScope {
  postMessage(message: unknown): void;
  addEventListener(type: "message", listener: (event: MessageEvent) => void): void;
}

/** The worker's scope. */
const scope = self as unknown as WorkerScope;

/** The built adapter, served by the dev server. */
const WASM_URL = "/drill.wasm";

/** The dictionary the engine spells words with, served by the dev server. */
const DICTIONARY_URL = "/cmudict.txt.gz";

/** The module, once it is loaded. */
let engine: DrillExports | null = null;

/** The load, once it is under way: the module, and the dictionary it speaks with. */
let booting: Promise<DrillExports> | null = null;

/**
 * Load the module and give it the dictionary.
 *
 * THE LOAD HAPPENS ONCE: the dictionary is a process-wide slot in the core, and the module is a
 * megabyte of WebAssembly — neither is worth loading twice.
 */
async function boot(): Promise<DrillExports> {
  if (engine) return engine;
  booting ??= (async () => {
    const response = await fetch(WASM_URL);
    if (!response.ok) {
      throw new Error(
        `${WASM_URL}: ${response.status} — build the engine with "npm run build:wasm"`,
      );
    }
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
    const loaded = instance.exports as unknown as DrillExports;

    // THE DICTIONARY GOES IN FIRST: the engine spells words through it, and the held phone
    // cannot be asked for at all without one.
    const gzip = await fetch(DICTIONARY_URL);
    if (!gzip.ok) throw new Error(`${DICTIONARY_URL}: ${gzip.status}`);
    const stream = new Blob([await gzip.arrayBuffer()])
      .stream()
      .pipeThrough(new DecompressionStream("gzip"));
    const text = await new Response(stream).text();
    const loaded2 = call(loaded, { fn: "dictionary_load", text });
    if (loaded2.code !== 0) {
      throw new Error(`the engine refused the dictionary: ${loaded2.text}`);
    }

    engine = loaded;
    return loaded;
  })();
  return booting;
}

/**
 * Ask the module something, and read its answer.
 *
 * THE MEMORY IS RE-READ AFTER THE CALL: growing the module's memory detaches every typed array
 * that was looking at it, so a view taken before the call is not a view of the answer.
 */
function call(loaded: DrillExports, request: unknown): { code: number; text: string } {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const ptr = loaded.drill_alloc(bytes.length);
  new Uint8Array(loaded.memory.buffer, ptr, bytes.length).set(bytes);
  const code = loaded.drill_call(ptr, bytes.length);
  loaded.drill_free(ptr, bytes.length);

  const result = new Uint8Array(
    loaded.memory.buffer,
    loaded.drill_result_ptr(),
    loaded.drill_result_len(),
  );
  return { code, text: new TextDecoder().decode(result) };
}

/** A request from the page, and the answer to it. */
interface Request {
  id: number;
  request: unknown;
}

/** The page's answer, or the page's error. */
interface Answer {
  id: number;
  code: number;
  text: string;
}

scope.addEventListener("message", (event: MessageEvent) => {
  const { id, request } = event.data as Request;
  void boot()
    .then((loaded) => {
      const { code, text } = call(loaded, request);
      scope.postMessage({ id, code, text } satisfies Answer);
    })
    .catch((error: unknown) => {
      const text = error instanceof Error ? error.message : String(error);
      scope.postMessage({
        id,
        code: 1,
        text: JSON.stringify({ error: text }),
      } satisfies Answer);
    });
});

// THE PAGE IS TOLD WHEN THE ENGINE IS READY: the drill asks for the catalogue as it starts, so
// the bridge is not installed until the engine can answer.
void boot()
  .then(() => scope.postMessage({ ready: true }))
  .catch((error: unknown) => {
    const text = error instanceof Error ? error.message : String(error);
    scope.postMessage({ ready: false, error: text });
  });
