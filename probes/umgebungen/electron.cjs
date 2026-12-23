/* oxlint-disable typescript/no-require-imports -- hier geht es um `require` */
// Hauptprozess, und ein Fenster mit `nodeIntegration`. Ein gewöhnliches Fenster ist Chromium und
// bekommt sein Bündel wie jeder Browser.
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { app, BrowserWindow } = require('electron');
const { init, read } = require('@schroeer-haren/dsv');

const datei = join(__dirname, '../../test/fixtures/synth/vereinsergebnis.dsv8');

app.whenReady().then(async () => {
  try {
    await init();
    const haupt = read(readFileSync(datei)).liste.personen.length;
    const window = new BrowserWindow({
      show: false,
      webPreferences: { nodeIntegration: true, contextIsolation: false, sandbox: false },
    });
    await window.loadFile(join(__dirname, 'fenster.html'));
    const fenster = await window.webContents.executeJavaScript(`(async () => {
      const { init, read } = require('@schroeer-haren/dsv');
      await init();
      return read(require('node:fs').readFileSync(${JSON.stringify(datei)})).liste.personen.length;
    })()`);
    console.log(`ERGEBNIS ${JSON.stringify({ haupt, fenster })}`);
    app.exit(0);
  } catch (error) {
    console.error(error);
    app.exit(1);
  }
});
