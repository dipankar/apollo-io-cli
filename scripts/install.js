#!/usr/bin/env node

"use strict";

const https = require("https");
const fs = require("fs");
const path = require("path");
const { execSync } = require("child_process");
const os = require("os");
const zlib = require("zlib");

const PACKAGE = require("../package.json");
const VERSION = PACKAGE.version;
const REPO = "Skelf-Research/apollo-io-cli";
const BIN_DIR = path.join(__dirname, "..", "bin");
const BINARY_NAME = os.platform() === "win32" ? "apollo.exe" : "apollo";
const BINARY_PATH = path.join(BIN_DIR, BINARY_NAME);

function getPlatformTarget() {
  const platform = os.platform();
  const arch = os.arch();

  const targets = {
    "darwin-x64": "x86_64-apple-darwin",
    "darwin-arm64": "aarch64-apple-darwin",
    "linux-x64": "x86_64-unknown-linux-gnu",
    "linux-arm64": "aarch64-unknown-linux-gnu",
    "win32-x64": "x86_64-pc-windows-msvc",
    "win32-arm64": "aarch64-pc-windows-msvc",
  };

  const key = `${platform}-${arch}`;
  const target = targets[key];

  if (!target) {
    console.error(
      `Unsupported platform: ${platform}-${arch}\n` +
        `Supported: ${Object.keys(targets).join(", ")}\n` +
        `You can build from source: cargo install --git https://github.com/${REPO}`
    );
    process.exit(1);
  }

  return target;
}

function getDownloadUrl(target) {
  const ext = os.platform() === "win32" ? ".zip" : ".tar.gz";
  return `https://github.com/${REPO}/releases/download/v${VERSION}/apollo-io-cli-v${VERSION}-${target}${ext}`;
}

function fetch(url) {
  return new Promise((resolve, reject) => {
    https
      .get(url, (res) => {
        if (res.statusCode === 302 || res.statusCode === 301) {
          return fetch(res.headers.location).then(resolve, reject);
        }
        if (res.statusCode !== 200) {
          reject(new Error(`Download failed: HTTP ${res.statusCode} from ${url}`));
          return;
        }
        const chunks = [];
        res.on("data", (chunk) => chunks.push(chunk));
        res.on("end", () => resolve(Buffer.concat(chunks)));
        res.on("error", reject);
      })
      .on("error", reject);
  });
}

async function extractTarGz(buffer) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "apollo-"));
  const tarPath = path.join(tmpDir, "archive.tar.gz");
  fs.writeFileSync(tarPath, buffer);

  execSync(`tar xzf "${tarPath}" -C "${tmpDir}"`, { stdio: "ignore" });

  // Find the binary in the extracted files
  const files = fs.readdirSync(tmpDir, { recursive: true });
  for (const file of files) {
    const filePath = path.join(tmpDir, file.toString());
    if (
      file.toString().endsWith("/apollo") ||
      file.toString() === "apollo" ||
      file.toString().endsWith("\\apollo")
    ) {
      return filePath;
    }
  }

  throw new Error("Could not find apollo binary in archive");
}

async function extractZip(buffer) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "apollo-"));
  const zipPath = path.join(tmpDir, "archive.zip");
  fs.writeFileSync(zipPath, buffer);

  // Use PowerShell on Windows to extract
  if (os.platform() === "win32") {
    execSync(
      `powershell -Command "Expand-Archive -Path '${zipPath}' -DestinationPath '${tmpDir}'"`,
      { stdio: "ignore" }
    );
  } else {
    execSync(`unzip -o "${zipPath}" -d "${tmpDir}"`, { stdio: "ignore" });
  }

  const files = fs.readdirSync(tmpDir, { recursive: true });
  for (const file of files) {
    const name = file.toString();
    if (name.endsWith("apollo.exe") || name === "apollo") {
      return path.join(tmpDir, name);
    }
  }

  throw new Error("Could not find apollo binary in archive");
}

async function main() {
  const target = getPlatformTarget();
  const url = getDownloadUrl(target);

  console.log(`Downloading apollo binary for ${target}...`);
  console.log(`  ${url}`);

  let buffer;
  try {
    buffer = await fetch(url);
  } catch (err) {
    console.error(
      `\nFailed to download pre-built binary.\n` +
        `  ${err.message}\n\n` +
        `You can build from source instead:\n` +
        `  cargo install --git https://github.com/${REPO}`
    );
    process.exit(1);
  }

  console.log(`Extracting...`);

  let binaryPath;
  if (os.platform() === "win32") {
    binaryPath = await extractZip(buffer);
  } else {
    binaryPath = await extractTarGz(buffer);
  }

  // Ensure bin directory exists
  if (!fs.existsSync(BIN_DIR)) {
    fs.mkdirSync(BIN_DIR, { recursive: true });
  }

  // Copy binary to bin/
  fs.copyFileSync(binaryPath, BINARY_PATH);
  fs.chmodSync(BINARY_PATH, 0o755);

  console.log(`Installed apollo to ${BINARY_PATH}`);
}

main().catch((err) => {
  console.error("Installation failed:", err.message);
  process.exit(1);
});
