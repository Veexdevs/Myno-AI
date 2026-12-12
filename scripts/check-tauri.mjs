#!/usr/bin/env node
/** Valida o scaffold Tauri antes do build/CI. */
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const conf = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8'));

const errors = [];
const need = (cond, msg) => { if (!cond) errors.push(msg); };

need(conf.productName === 'Myno AI', 'productName must be "Myno AI"');
need(typeof conf.identifier === 'string' && /^[a-z][a-z0-9_-]*(\.[a-z][a-z0-9_-]*)+$/i.test(conf.identifier), 'identifier looks invalid');
need(!!conf.version, 'version is required');
need(conf.build?.frontendDist === '../dist', 'frontendDist must point to ../dist');
need(conf.app?.withGlobalTauri === true, 'withGlobalTauri must be enabled');
need(conf.bundle?.createUpdaterArtifacts === true, 'bundle.createUpdaterArtifacts must be true');
need(typeof conf.plugins?.updater?.pubkey === 'string' && conf.plugins.updater.pubkey.length > 20, 'updater pubkey missing');
need(Array.isArray(conf.plugins?.updater?.endpoints) && conf.plugins.updater.endpoints.length > 0, 'updater endpoints missing');
need(existsSync(join(root, 'assets/logo.png')), 'assets/logo.png missing');
need(existsSync(join(root, 'src-tauri/icons/icon.ico')), 'src-tauri/icons/icon.ico missing (run: npx tauri icon)');

if (existsSync(join(root, 'src-tauri/capabilities/default.json'))) {
  const cap = JSON.parse(readFileSync(join(root, 'src-tauri/capabilities/default.json'), 'utf8'));
  const perms = Array.isArray(cap.permissions) ? cap.permissions.flatMap((p) => (typeof p === 'string' ? [p] : [p.identifier || ''])).join(' ') : '';
  need(perms.includes('core:default'), 'capabilities must include core:default');
  need(perms.includes('fs:allow-write-text-file'), 'capabilities must include fs:allow-write-text-file');
  need(perms.includes('dialog:allow-save'), 'capabilities must include dialog:allow-save');
  need(perms.includes('updater:allow-check'), 'capabilities must include updater:allow-check');
  need(perms.includes('notification:allow-notify'), 'capabilities must include notification:allow-notify');
} else {
  errors.push('capabilities/default.json missing');
}

if (errors.length) {
  console.error('Tauri scaffold check FAILED:');
  for (const e of errors) console.error('  - ' + e);
  process.exit(1);
}
console.log('Tauri scaffold OK: identifier=' + conf.identifier + ' version=' + conf.version + ' targets=' + (conf.bundle.targets ?? 'all'));
