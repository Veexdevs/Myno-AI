#!/usr/bin/env node
/**
 * Copia o site estático (raiz do repo) para dist/, que é o que o Tauri
 * empacota como frontend. O deploy web (Vercel) continua usando a raiz.
 */
import { cpSync, mkdirSync, rmSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const dist = join(root, 'dist');

const files = ['index.html', 'manifest.webmanifest'];
const dirs = ['assets'];

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });

for (const f of files) {
  const src = join(root, f);
  if (existsSync(src)) cpSync(src, join(dist, f), { recursive: true });
}
for (const d of dirs) {
  const src = join(root, d);
  if (existsSync(src)) cpSync(src, join(dist, d), { recursive: true });
}

console.log('dist/ ready (site copied for Tauri bundle)');
