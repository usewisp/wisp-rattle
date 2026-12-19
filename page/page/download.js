import {circuitBase} from './config.js';
import {sizes} from './sizes.js';

export async function bytes(path) {
  const name = path.slice(2);
  const circuitAsset = name.startsWith('circuit2.');
  const base = new URL(circuitAsset ? circuitBase : './', location.href);
  if (base.origin !== location.origin || !base.pathname.endsWith('/')) {
    throw Error('Use a same-origin circuit directory ending in /.');
  }
  const url = new URL(name, base);
  const total = sizes[name];
  function report(loaded) {
    if (circuitAsset) {
      window.dispatchEvent(new CustomEvent('race:download', {detail: {name, loaded, total}}));
    }
  }
  report(0);
  try {
    const response = await fetch(url, {mode: 'same-origin', redirect: 'error'});
    if (!response.ok) throw Error('HTTP ' + response.status);
    // The stream contains decoded bytes even if Content-Length reflects compression.
    const data = new Uint8Array(total);
    const reader = response.body.getReader();
    let offset = 0;
    for (;;) {
      const {value, done} = await reader.read();
      if (done) break;
      if (value.length > total - offset) throw Error('File too large');
      data.set(value, offset);
      offset += value.length;
      report(offset);
    }
    if (offset !== total) throw Error('Incomplete file');
    return data;
  } catch (error) {
    if (error instanceof RangeError) throw error;
    throw Error('Download failed for ' + name, {cause: error});
  }
}
