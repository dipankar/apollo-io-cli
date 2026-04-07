#!/usr/bin/env node

"use strict";

const { execFileSync } = require("child_process");
const path = require("path");
const os = require("os");

const ext = os.platform() === "win32" ? ".exe" : "";
const binary = path.join(__dirname, `apollo${ext}`);

try {
  const result = execFileSync(binary, process.argv.slice(2), {
    stdio: "inherit",
    env: process.env,
  });
} catch (err) {
  if (err.status !== null) {
    process.exit(err.status);
  }
  if (err.code === "ENOENT") {
    console.error(
      "apollo binary not found. Try reinstalling:\n  npm install -g apollo-io-cli"
    );
    process.exit(1);
  }
  throw err;
}
