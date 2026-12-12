#!/usr/bin/env node
/**
 * Anexa as permissões nativas do app ao AndroidManifest.xml gerado pelo
 * `tauri android init`. O modelo Tauri não adiciona essas permissões por
 * padrão (apenas INTERNET) — exigência para obter acesso nativo a câmera,
 * microfone, localização e notificações no APK.
 *
 * Idempotente: não duplica permissões já presentes.
 */
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const manifest = join(root, 'src-tauri/gen/android/app/src/main/AndroidManifest.xml');

if (!existsSync(manifest)) {
  console.error('Manifest not found: ' + manifest);
  console.error('Run `npm run tauri android init` first.');
  process.exit(1);
}

const NEEDED = [
  'android.permission.CAMERA',
  'android.permission.RECORD_AUDIO',
  'android.permission.ACCESS_FINE_LOCATION',
  'android.permission.ACCESS_COARSE_LOCATION',
  'android.permission.POST_NOTIFICATIONS',
  'android.permission.INTERNET',
];

let xml = readFileSync(manifest, 'utf8');

// O Tauri usa com.tauri.* como placeholder; o manifest gerado já cita INTERNET.
// Se o arquivo não declara INTERNET, o inserimos também (idempotente).
for (const perm of NEEDED) {
  if (xml.includes(perm)) continue;
  const line = `    <uses-permission android:name="${perm}" />\n`;
  if (xml.includes('android.permission.INTERNET')) {
    // insere depois da linha da INTERNET
    xml = xml.replace(/(\s*<uses-permission android:name="android\.permission\.INTERNET"[^>]*\/>)/, '$1\n' + line.trim());
  } else {
    // insere antes da tag <application ou </manifest, se existirem
    if (xml.includes('<application')) {
      xml = xml.replace('<application', line + '    <application');
    } else {
      xml = xml.replace('</manifest>', line + '</manifest>');
    }
  }
}

writeFileSync(manifest, xml);
console.log('Android manifest: all runtime permissions patched in ✔');
