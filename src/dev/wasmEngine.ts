/**
 * The browser's engine: the drill's own Rust core, compiled to WebAssembly.
 *
 * WHY: the browser preview is not the app. The app asks the Rust core over Tauri; a plain
 * browser has no bridge, so the preview needs an engine of its own. It is the SAME engine — the
 * drill's core (`crates/drill-core`) compiled to wasm32 — so what the preview renders is what the
 * app renders, body for body.
 *
 * WHY NOT THE FIXTURES: the preview used to replay the engine's dumped renders, and only the
 * three calibrated bodies had been dumped. A body between two of them could only be answered
 * with the nearest one's renders, so the body triangle moved the body while the voice stepped
 * between three voices. The engine has no such gap: it blends the three bodies continuously.
 *
 * THE ENGINE IS IN WORKERS, not on this thread: a render is slow — a held phone is a second of
 * voice through a simulated airway, and it takes the best part of a second to compute. This
 * thread is the one that draws the drill, so a render here is a frozen page. The app gets the
 * same separation for free — the Tauri crate renders in Rust, on the thread that answers the IPC
 * message — and a worker is how the browser gets it. See `src/dev/wasmWorker.ts`.
 *
 * THERE IS MORE THAN ONE WORKER, because a body's change is several renders: the word's track
 * and one held phone per phone. One worker would do them one after another and the learner would
 * wait for all of them; a pool does them at once, and the wait becomes the slowest one instead of
 * the sum.
 *
 * THE SHIPPED APP CARRIES NO WASM: this module is reached only through `src/dev/bridge.ts`,
 * which is dead code in a production build (`import.meta.env.DEV`), so the packaged app still
 * has no WASM and no second implementation of the core
 * ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]).
 *
 * THE BOUNDARY IS A C ABI, not wasm-bindgen: the core is a plain Rust crate, and the adapter
 * (`crates/drill-wasm`) speaks JSON over the same convention Chimera's own browser crate uses —
 * allocate a buffer, write the request into it, call, then read the result out of the module's
 * linear memory.
 */

declare global {
  interface Window {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>;
    };
  }
}

/**
 * The commands the drill asks for, and the adapter's own names for them.
 *
 * THEY ARE THE SAME NAMES ON PURPOSE: the app's commands and the browser's adapter answer the
 * same call with the same arguments, so the drill cannot tell which one it is talking to.
 */
const COMMANDS = [
  "catalog",
  "plan_target",
  "render_target",
  "word_trajectory",
  "word_sustain",
  "stimulus_trajectory",
  "perception_exercises",
  "record_exercise_session",
  "list_exercise_sessions",
  "measure_attempt",
  "airway_model",
  "airway_frame",
  "airway_areas",
  "airway_transfer",
  "drop_airway_model",
] as const;

/**
 * The commands that read the engine's airway models.
 *
 * THEY ARE NOT FREE TO MOVE BETWEEN WORKERS: a model is created in one engine and its id is
 * meaningless in another, so a frame asked for by id has to go back to the engine that made the
 * model. Every other command is a pure function of its arguments, so any worker can answer it.
 */
const MODEL_COMMANDS = new Set([
  "airway_model",
  "airway_frame",
  "airway_areas",
  "airway_transfer",
  "drop_airway_model",
]);

/** The engine's sample rate: the one the app answers with. */
const SAMPLE_RATE = 48000;

/**
 * How many engines the preview runs.
 *
 * A body's change is one track plus one held phone per phone, and each of those is a render of
 * about a second of voice. Six is the number of renders the drill's longest word needs; more than
 * that would be engines nobody is waiting for.
 */
const POOL_SIZE = 6;

/** A request that is waiting for its answer. */
interface Pending {
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

/** What the worker says when it is up, or when it could not come up. */
interface Ready {
  ready?: boolean;
  error?: string;
}

/** What the worker says about a request. */
interface Answer {
  id: number;
  code: number;
  text: string;
}

/** One engine: its worker, the requests it owes answers for, and how busy it is. */
interface Engine {
  worker: Worker;
  pending: Map<number, Pending>;
  nextId: number;
  busy: number;
}

/**
 * Install the engine as the bridge the drill talks to.
 *
 * IT IS INSTALLED OVER `window.__TAURI_INTERNALS__`, exactly where the Tauri bridge lives, so
 * the drill's own `invoke` calls reach the engine without the drill knowing which one it has.
 *
 * THE BRIDGE IS NOT INSTALLED UNTIL THE ENGINES ARE READY: the drill asks for the catalogue as
 * it starts, so a bridge that answered "no engine yet" would be a bridge that failed the first
 * call.
 */
export async function installWasmEngine(): Promise<void> {
  if (window.__TAURI_INTERNALS__) return;

  const engines: Engine[] = [];
  const ready: Promise<void>[] = [];

  for (let index = 0; index < POOL_SIZE; index++) {
    const worker = new Worker(new URL("./wasmWorker.ts", import.meta.url), { type: "module" });
    const engine: Engine = { worker, pending: new Map(), nextId: 1, busy: 0 };
    engines.push(engine);
    ready.push(
      new Promise<void>((resolve, reject) => {
        worker.addEventListener("message", (event: MessageEvent) => {
          const data = event.data as Ready & Partial<Answer>;

          if (data.ready !== undefined) {
            if (data.ready) resolve();
            else reject(new Error(data.error ?? "the browser engine did not start"));
            return;
          }

          const { id, code, text } = data as Answer;
          const waiting = engine.pending.get(id);
          if (!waiting) return;
          engine.pending.delete(id);
          engine.busy -= 1;

          // THE ANSWER IS THE MODULE'S OWN TEXT: the worker hands back what the module wrote, and
          // the drill's own error handling reads it the same way in every host.
          let value: unknown;
          try {
            value = text ? JSON.parse(text) : undefined;
          } catch {
            waiting.reject(new Error("the engine's answer is not JSON"));
            return;
          }
          if (code !== 0) {
            const message =
              value && typeof value === "object" && "error" in value
                ? String((value as { error: unknown }).error)
                : text;
            waiting.reject(new Error(explain(message)));
            return;
          }
          waiting.resolve(value);
        });

        worker.addEventListener("error", (event: ErrorEvent) => {
          const error = new Error(`the browser engine failed: ${event.message}`);
          for (const waiting of engine.pending.values()) waiting.reject(error);
          engine.pending.clear();
          engine.busy = 0;
          reject(error);
        });
      }),
    );
  }

  // THE OWNER OF A MODEL: the engine that created it, because a model id means nothing in
  // another engine.
  const modelOwners = new Map<number, Engine>();

  /** The engine with the least work on it: the renders then spread over the pool. */
  function idleEngine(): Engine {
    let idle = engines[0]!;
    for (const engine of engines) {
      if (engine.busy < idle.busy) idle = engine;
    }
    return idle;
  }

  /** The engine that owns a model, or the one with the least work on it. */
  function engineFor(modelId: unknown): Engine {
    const owner = typeof modelId === "number" ? modelOwners.get(modelId) : undefined;
    return owner ?? idleEngine();
  }

  const invoke = async (cmd: string, args: Record<string, unknown> = {}): Promise<unknown> => {
    if (cmd === "sample_rate") return SAMPLE_RATE;
    if (!(COMMANDS as readonly string[]).includes(cmd)) {
      throw new Error(`the browser engine has no command "${cmd}"`);
    }

    const engine = MODEL_COMMANDS.has(cmd)
      ? cmd === "airway_model"
        ? idleEngine()
        : engineFor(args.modelId)
      : idleEngine();

    const id = engine.nextId++;
    const answer = new Promise<unknown>((resolve, reject) => {
      engine.pending.set(id, { resolve, reject });
    });
    engine.busy += 1;
    engine.worker.postMessage({ id, request: { fn: cmd, ...args } });

    const value = await answer;

    // A model is remembered by the engine that made it: its id is only meaningful there.
    if (cmd === "airway_model" && value && typeof value === "object") {
      const model = (value as { model?: unknown }).model;
      if (typeof model === "number") modelOwners.set(model, engine);
    }
    return value;
  };

  await Promise.all(ready);

  window.__TAURI_INTERNALS__ = { invoke };
  console.info(
    `phoneme-coach: the browser is running the drill's own engine, compiled to WebAssembly (${POOL_SIZE} engines)`,
  );
}

/**
 * The engine's refusal, made actionable.
 *
 * WHY IT IS REWRITTEN: the module refuses a command it does not have, and that happens when the
 * compiled engine is older than the code calling it — a `drill.wasm` left over from an earlier
 * build. The bare refusal names the missing command, which reads like a bug in the drill rather
 * than a stale binary, so the answer says what to do about it instead.
 *
 * ONLY A COMMAND THE DRILL ASKS FOR IS REWRITTEN: the bridge refuses anything else before it
 * reaches the module, so a module that refuses one of the drill's own commands is an engine that
 * predates it. Any other error keeps its own words, because there the engine's message is the
 * accurate one.
 */
export function explain(message: string): string {
  const refused = /^unknown command "([^"]+)"$/.exec(message);
  if (!refused) return message;
  const command = refused[1];
  if (!command) return message;
  if (!(COMMANDS as readonly string[]).includes(command)) return message;
  return `the browser engine does not know the command "${command}": the compiled engine is older than the code that calls it. Rebuild it with "npm run build:wasm" and reload the page.`;
}
