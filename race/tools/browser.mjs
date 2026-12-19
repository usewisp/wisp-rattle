import {createRequire} from 'node:module';
import {homedir} from 'node:os';
import {join} from 'node:path';

const require = createRequire(import.meta.url);
const {chromium} = require('playwright');

export function launch() {
  return chromium.launch({
    executablePath: join(homedir(), '.cache/ms-playwright/chromium-1243/chrome-linux64/chrome'),
    headless: true,
    args: ['--enable-precise-memory-info'],
  });
}
