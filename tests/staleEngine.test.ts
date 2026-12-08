/**
 * The engine's refusal, when the engine is older than the code that calls it.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) A REFUSAL OF A COMMAND THE DRILL ASKS FOR IS NAMED AS WHAT IT IS — an engine older than
 *      the code — and the rebuild is named with it. The bare refusal names the missing command
 *      instead, which reads like a bug in the drill rather than a stale binary.
 *   b) THE REBUILD IS NAMED — the answer says how to fix it, so the failure is actionable without
 *      the reader having to know that the browser's engine is a build artefact.
 *   c) AN ERROR THAT IS NOT A STALE ENGINE IS LEFT ALONE — every other refusal keeps its own
 *      words, because the engine's own message is the accurate one there.
 */
import { describe, expect, test } from "bun:test";

import { explain } from "../src/dev/wasmEngine.ts";

describe("the engine's refusal", () => {
  test("a refused command the drill asks for is named as a stale engine", () => {
    const message = explain('unknown command "measure_attempt"');

    expect(message).toContain("measure_attempt");
    expect(message).toContain("older than the code");
  });

  test("the answer says how to fix it", () => {
    const message = explain('unknown command "measure_attempt"');

    expect(message).toContain("npm run build:wasm");
  });

  test("an error that is not a stale engine keeps its own words", () => {
    const message = explain("the capture is not base64: a group of one character");

    expect(message).toBe("the capture is not base64: a group of one character");
  });

  test("a refusal of something else is left alone", () => {
    const message = explain('unknown command "not_a_command"');

    expect(message).toBe('unknown command "not_a_command"');
  });

  test("an error that merely mentions a command is left alone", () => {
    const message = explain('the command "measure_attempt" was refused by the model');

    expect(message).toBe('the command "measure_attempt" was refused by the model');
  });
});
