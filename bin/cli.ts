#!/usr/bin/env node

import { spawnSync } from 'child_process';
import * as path from 'path';
import * as fs from 'fs';

function resolveBinary(): string | null {
  const rootDir = path.resolve(__dirname, '..');
  const releaseBin = path.join(rootDir, 'target', 'release', 'mcp-auditor');
  const debugBin = path.join(rootDir, 'target', 'debug', 'mcp-auditor');

  if (fs.existsSync(releaseBin)) {
    return releaseBin;
  }
  if (fs.existsSync(debugBin)) {
    return debugBin;
  }

  // Fallback: Check if cargo is available to build locally
  const cargoCheck = spawnSync('cargo', ['--version']);
  if (cargoCheck.status === 0) {
    console.log('[mcp-auditor] Building Rust binary via cargo...');
    const buildRes = spawnSync('cargo', ['build', '--release'], { cwd: rootDir, stdio: 'inherit' });
    if (buildRes.status === 0 && fs.existsSync(releaseBin)) {
      return releaseBin;
    }
  }

  return null;
}

function main(): void {
  const binaryPath = resolveBinary();

  if (binaryPath) {
    const result = spawnSync(binaryPath, process.argv.slice(2), { stdio: 'inherit' });
    process.exit(result.status ?? 0);
  } else {
    console.error('[mcp-auditor] Error: Native mcp-auditor binary not found.');
    console.error('Please ensure Rust/cargo is installed or build the crate using `cargo build --release`.');
    process.exit(1);
  }
}

main();
