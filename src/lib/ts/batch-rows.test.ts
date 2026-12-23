import assert from "node:assert/strict";
import { test } from "node:test";
import { batchFileNames, readBatchTable } from "./batch-rows";

test("the first row names the values and empty rows are left out", () => {
  const { columns, rows } = readBatchTable("\uFEFFname;grade;\nAda;A;x\n;;\n\"Hopper; Grace\";B;y\n");
  assert.deepEqual(columns, ["name", "grade", "column-3"]);
  assert.deepEqual(rows.map((row) => row.name), ["Ada", "Hopper; Grace"]);
});

test("file names use the row and never clash", () => {
  const rows = [{ name: "Ada" }, { name: "ada" }, { name: "A/B" }];
  assert.deepEqual(batchFileNames("Letter {name}", rows), ["Letter Ada", "Letter ada-2", "Letter A-B"]);
  assert.deepEqual(batchFileNames("{number}", rows), ["1", "2", "3"]);
  assert.deepEqual(batchFileNames("../{name}", rows.slice(0, 1)), ["-Ada"]);
});
