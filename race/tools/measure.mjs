import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {mkdir, writeFile} from 'node:fs/promises';
import {launch} from './browser.mjs';
import {options, serve} from './serve.mjs';

const median = values => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
const round = n => Number(n.toFixed(3));
const mib = bytes => round(bytes / 2 ** 20);

// Chromium may keep spare renderers. Sample the largest renderer in this
// single-page browser, including both resident pools and their WASM heaps.
async function memorySampler(browser) {
  const cdp = await browser.newBrowserCDPSession();
  const {processInfo} = await cdp.send('SystemInfo.getProcessInfo');
  await cdp.detach();
  const pids = processInfo.filter(p => p.type === 'renderer').map(p => p.id);
  return () => {
    let peak = 0;
    function sample() {
      for (const pid of pids) {
        try {
          const status = readFileSync(`/proc/${pid}/status`, 'utf8');
          const rss = /^VmRSS:\s+(\d+) kB/m.exec(status);
          if (rss) peak = Math.max(peak, Number(rss[1]));
        } catch {
          // A spare process may exit, or /proc may be unavailable.
        }
      }
    }
    sample();
    const timer = setInterval(sample, 50);
    return () => {
      clearInterval(timer);
      sample();
      return peak ? round(peak / 1024) : null;
    };
  };
}

async function measure(url, forced) {
  const browser = await launch();
  try {
    const page = await browser.newPage();
    page.on('pageerror', error => console.error(error));
    if (forced) {
      // ffjavascript reads this on the page when it first creates the curve.
      await page.addInitScript(n => {
        Object.defineProperty(navigator, 'hardwareConcurrency', {value: n});
      }, forced);
    }
    await page.goto(url + (forced ? '?workers=' + forced : ''));
    const settings = await page.evaluate(async () => {
      const {workers} = await window.race.ready;
      return {
        hardwareConcurrency: navigator.hardwareConcurrency,
        legacy_workers: window.curve_bn128.tm.workers.length,
        new_workers: workers,
        isolated: crossOriginIsolated,
      };
    });
    const hc = settings.hardwareConcurrency;
    if (forced) assert.equal(hc, forced);
    assert.equal(settings.legacy_workers, Math.min(hc, 64));
    assert.equal(settings.new_workers, Math.min(hc, 8));
    assert.equal(page.workers().filter(w => w.url().endsWith('/race.js')).length, settings.new_workers);

    const startSampling = await memorySampler(browser);
    const samples = {legacy: [], new: []};
    for (let iteration = 0; iteration <= 5; iteration++) {
      for (const side of ['legacy', 'new']) {
        const stop = startSampling();
        let result, rss;
        try {
          result = await page.evaluate(async side => {
            let heap = null;
            const onProgress = ({detail}) => {
              if (detail.phase === 'verifying') heap = performance.memory?.usedJSHeapSize ?? null;
            };
            window.addEventListener('race:progress', onProgress);
            try {
              const {ms, verified, publicSignals} = await (side === 'legacy'
                ? window.race.runLegacy(1) : window.race.runNew(1));
              const signals = JSON.stringify(publicSignals);
              window.firstSignals ??= signals;
              if (signals !== window.firstSignals) throw Error('Public signals changed');
              return {ms: ms[0], verified: verified[0], heap};
            } finally {
              window.removeEventListener('race:progress', onProgress);
            }
          }, side);
        } finally {
          rss = stop();
        }
        assert.equal(result.verified, true);
        samples[side].push({
          ms: round(result.ms), verified: result.verified,
          js_heap_mib: result.heap === null ? null : mib(result.heap), renderer_rss_mib: rss,
        });
      }
    }
    function stats([warmup, ...runs]) {
      const rss = runs.map(s => s.renderer_rss_mib).filter(n => n !== null);
      return {
        median_ms: median(runs.map(s => s.ms)),
        peak_renderer_rss_mib: rss.length ? Math.max(...rss) : null,
        warmup, runs,
      };
    }
    return {
      config: forced ? 'forced-' + forced : 'reported',
      chromium: browser.version(), ...settings,
      legacy: stats(samples.legacy), new: stats(samples.new),
    };
  } finally {
    await browser.close();
  }
}

const dir = new URL('../measurements/', import.meta.url);
await mkdir(dir, {recursive: true});
const {server, url} = await serve(options());
try {
  const lines = [], summary = [];
  for (const forced of [null, 2, 4]) {
    const row = await measure(url, forced);
    const line = JSON.stringify(row);
    console.log(line);
    lines.push(line);
    summary.push({
      config: row.config, legacy_ms: row.legacy.median_ms, new_ms: row.new.median_ms,
      legacy_mem_mib: row.legacy.peak_renderer_rss_mib, new_mem_mib: row.new.peak_renderer_rss_mib,
    });
  }
  await writeFile(new URL('samples.jsonl', dir), lines.join('\n') + '\n');
  await writeFile(new URL('summary.json', dir), JSON.stringify(summary, null, 2) + '\n');
} finally {
  server.close();
}
