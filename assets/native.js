/**
 * Myno AI — Native bridge (Tauri v2)
 * ----------------------------------
 * Detecta se o app está rodando dentro do shell nativo (window.__TAURI__)
 * e expõe window.Native, com as primitivas usadas pelas funções de chat:
 * arquivos (save/download), área de transferência, compartilhamento,
 * notificações, fala, checagem de atualização e permissões do aparelho.
 *
 * Quando o app roda no navegador (PWA / site publicado), as mesmas funções
 * caem para as APIs web (navigator.clipboard / navigator.share / etc.).
 */
(function () {
  'use strict';

  var tauri = (typeof window !== 'undefined' && window.__TAURI__) || null;
  var isTauri = !!(tauri && tauri.core && (tauri.fs || tauri.dialog || tauri.updater || tauri.clipboardManager || tauri.notification));
  var isDesktop = !!(tauri && tauri.updater); // o updater só existe em desktop

  function isNative() { return isTauri; }
  function isDesktopNative() { return isDesktop; }
  function isMobileNative() { return isTauri && !isDesktop; }
  function platform() { return !isTauri ? 'web' : (isDesktop ? 'desktop' : 'mobile'); }

  // ---------- Notificações ----------
  async function requestPermission() {
    try {
      if (tauri && tauri.notification && typeof tauri.notification.requestPermission === 'function') {
        var tauriPerm = await tauri.notification.requestPermission();
        if (typeof tauriPerm === 'string') return tauriPerm;
        if (tauriPerm && tauriPerm.granted != null) return tauriPerm.granted ? 'granted' : 'denied';
        return 'granted';
      }
      if ('Notification' in window) return await Notification.requestPermission();
    } catch (_) { /* segue para fallback web */ }
    return 'default';
  }

  async function notify(title, body) {
    try {
      if (tauri && tauri.notification && typeof tauri.notification.sendNotification === 'function') {
        // API v2 espera um objeto: { title, body, icon, ... }
        var n = tauri.notification.sendNotification({
          title: String(title),
          body: body ? String(body) : ''
        });
        return n !== false;
      }
      if ('Notification' in window && Notification.permission === 'granted') {
        var note = body ? new Notification(title, { body: body }) : new Notification(title);
        return !!note;
      }
      return false;
    } catch (_) { return false; }
  }

  // ---------- Área de transferência ----------
  function copyTextWeb(text) {
    return new Promise(function (resolve) {
      try {
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(String(text)).then(function () { resolve(true); }, function () { resolve(copyTextFallback(text)); });
          return;
        }
      } catch (_) {}
      resolve(copyTextFallback(text));
    });
  }

  function copyTextFallback(text) {
    try {
      var ta = document.createElement('textarea');
      ta.value = String(text);
      ta.setAttribute('readonly', '');
      ta.style.position = 'fixed';
      ta.style.top = '0';
      ta.style.left = '0';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      var ok = document.execCommand('copy');
      ta.remove();
      return ok;
    } catch (_) { return false; }
  }

  function copyText(text) {
    if (tauri && tauri.clipboardManager && typeof tauri.clipboardManager.writeText === 'function') {
      return tauri.clipboardManager.writeText(String(text)).then(function () { return true; }, function () { return copyTextWeb(text); });
    }
    return copyTextWeb(text);
  }

  // ---------- Compartilhar ----------
  function shareText(text) {
    if (isTauri && typeof navigator.share === 'function') {
      try {
        return navigator.share({ title: 'Myno AI', text: String(text) }).then(function () { return true; }, function (err) {
          if (err && err.name === 'AbortError') return false;
        });
      } catch (_) {}
    }
    // Fallback web/native: copia
    return copyText(text);
  }

  // ---------- Salvar arquivos ----------
  function downloadFileWeb(filename, content) {
    var blob = new Blob([String(content)], { type: 'text/markdown;charset=utf-8' });
    var url = URL.createObjectURL(blob);
    var a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 4000);
    return null;
  }

  /**
   * Salva um arquivo. No app nativo abre o diálogo de salvar do sistema;
   * no navegador baixa como arquivo. Retorna o caminho salvo (ou null).
   */
  function saveFile(filename, content, opts) {
    opts = opts || {};
    if (isTauri && tauri.dialog && typeof tauri.dialog.save === 'function' && tauri.fs && typeof tauri.fs.writeTextFile === 'function') {
      var filters = opts.filters || [{ name: 'Markdown / Texto', extensions: ['md', 'txt'] }];
      return tauri.dialog.save({
        defaultPath: filename,
        title: opts.title || 'Salvar',
        filters: filters
      }).then(function (path) {
        if (!path) return null; // usuário cancelou
        return tauri.fs.writeTextFile(path, String(content)).then(function () { return path; });
      }).catch(function () {
        // Se falhar nativamente (ex.: permissão), faz fallback web
        return downloadFileWeb(filename, content);
      });
    }
    return Promise.resolve(downloadFileWeb(filename, content));
  }

  // ---------- Atualizações ----------
  /**
   * Verifica se há atualização para desktop (EXE / Linux).
   * No mobile, updater não existe — informa que a atualização vem do GitHub Releases.
   */
  function checkForUpdates() {
    if (isTauri && tauri.updater && typeof tauri.updater.check === 'function') {
      return tauri.updater.check().then(function (update) {
        if (!update) return { available: false };
        return {
          available: true,
          version: update.version,
          notes: update.body || '',
          install: function () {
            return update.downloadAndInstall(function () {}).then(function () {
              if (tauri.process && typeof tauri.process.relaunch === 'function') {
                return tauri.process.relaunch();
              }
            }).catch(function () {});
          }
        };
      }).catch(function (err) {
        return { available: false, error: String(err) };
      });
    }
    return Promise.resolve({ available: false, reason: isTauri ? 'mobile-releases' : 'web' });
  }

  // ---------- Diálogo de confirmação nativo ----------
  function confirmNative(message, title) {
    if (tauri && tauri.dialog && typeof tauri.dialog.ask === 'function') {
      try { return tauri.dialog.ask(String(message), { title: title || 'Myno AI', okLabel: 'Atualizar', cancelLabel: 'Agora não' }); } catch (_) {}
    }
    if (typeof window.confirm === 'function') {
      return Promise.resolve(window.confirm(String(message)));
    }
    return Promise.resolve(false);
  }

  // ---------- Permissões do aparelho ----------
  function requestDevicePermissions() {
    var results = {};
    var chain = Promise.resolve();

    chain = chain.then(function () {
      return requestPermission().then(function (s) { results.notifications = s; });
    });

    // Web-side (navegador/webview): câmera, microfone, localização, área de transferência
    chain = chain.then(function () {
      if (navigator.mediaDevices && navigator.mediaDevices.getUserMedia) {
        return navigator.mediaDevices.getUserMedia({ video: true, audio: true }).then(function (stream) {
          stream.getTracks().forEach(function (track) { track.stop(); });
          results.camera = 'granted';
          results.microphone = 'granted';
        }, function () {
          return navigator.mediaDevices.getUserMedia({ video: true }).then(function (cam) {
            cam.getTracks().forEach(function (t) { t.stop(); });
            results.camera = 'granted';
          }).catch(function () { results.camera = 'denied'; }).then(function () {
            return navigator.mediaDevices.getUserMedia({ audio: true }).then(function (mic) {
              mic.getTracks().forEach(function (t) { t.stop(); });
              results.microphone = 'granted';
            }).catch(function () { results.microphone = 'denied'; });
          });
        });
      }
    });

    chain = chain.then(function () {
      if (navigator.geolocation) {
        return new Promise(function (resolve) {
          navigator.geolocation.getCurrentPosition(
            function () { results.location = 'granted'; resolve(); },
            function () { results.location = 'denied'; resolve(); },
            { timeout: 10000 }
          );
        });
      }
    });

    chain = chain.then(function () {
      if (navigator.clipboard && navigator.clipboard.read) {
        return navigator.clipboard.read().then(function () { results.clipboard = 'granted'; }, function () { results.clipboard = 'denied'; });
      }
    });

    return chain.then(function () { return results; });
  }

  // ---------- Fala ----------
  function speakText(text, lang) {
    if (!('speechSynthesis' in window)) return false;
    try {
      window.speechSynthesis.cancel();
      var utterance = new SpeechSynthesisUtterance(String(text));
      utterance.lang = lang || 'pt-BR';
      window.speechSynthesis.speak(utterance);
      return true;
    } catch (_) { return false; }
  }

  window.Native = {
    isNative: isNative,
    isDesktopNative: isDesktopNative,
    isMobileNative: isMobileNative,
    platform: platform,
    requestDevicePermissions: requestDevicePermissions,
    requestPermission: requestPermission,
    notify: notify,
    copyText: copyText,
    shareText: shareText,
    saveFile: saveFile,
    downloadFileWeb: downloadFileWeb,
    checkForUpdates: checkForUpdates,
    confirmNative: confirmNative,
    speakText: speakText
  };
})();
