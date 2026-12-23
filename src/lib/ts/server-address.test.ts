import assert from "node:assert/strict";
import { test } from "node:test";
import { isUnencryptedAddress } from "./server-address";

test("only plain addresses of other computers are unencrypted", () => {
  for (const address of ["http://drive.example.com", " http://192.168.1.20:8080 ", "http://localhost.example.com", "http://127.example.com"]) {
    assert.equal(isUnencryptedAddress(address), true, address);
  }
  for (const address of ["https://drive.example.com", "http://localhost:3000", "http://127.0.0.1", "http://[::1]:3000", "drive", ""]) {
    assert.equal(isUnencryptedAddress(address), false, address);
  }
});
