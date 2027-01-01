// Runs the built package as a JavaScript caller loads it. The one argument
// is the path of the package's entry: `mise run test:wasm` gives the package
// built from source, and the release the one installed from the tarball it
// publishes. It holds the exported names and the known answer of each.

import assert from "node:assert/strict";
import { argv } from "node:process";
import { describe, it } from "node:test";
import { pathToFileURL } from "node:url";

const [, , entry] = argv;
const lab = await import(pathToFileURL(entry).href);

describe("the built package", () => {
  it("exports this function and no other", () => {
    const functions = Object.keys(lab).filter(
      (name) => typeof lab[name] === "function",
    );
    assert.deepEqual(functions, ["answer"]);
  });

  it("answer", () => {
    assert.equal(lab.answer(), 42);
  });
});
