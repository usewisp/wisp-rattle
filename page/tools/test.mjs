import {reference} from './reference.mjs';
import assert from 'node:assert/strict';
import {mkdirSync, writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {cpus, homedir} from 'node:os';
import {join} from 'node:path';
import {serve, csp} from './serve.mjs';

const require = createRequire(import.meta.url);
const {chromium} = require(reference('playwright'));
const root = join(import.meta.dirname, '..');
const shots = join(root, 'shots');
mkdirSync(shots, {recursive: true});
const executablePath = join(homedir(), '.cache/ms-playwright/chromium-1243/chrome-linux64/chrome');
const browser = await chromium.launch({executablePath, headless: true});
const {server, url} = await serve();
const report = {cpu: cpus()[0].model, node: process.version, chromium: browser.version(),
  playwright: require(reference('playwright/package.json')).version, runs: []};
const views = [[360,740], [390,844], [768,1024], [1366,768], [1920,1080]];

async function state(page, expected) {
  await page.waitForFunction(value => [value, 'error'].includes(document.body.dataset.state),
    expected, {timeout: 150000});
  const error = await page.locator('#error').textContent();
  if (expected !== 'error') assert.equal(error, '', expected + ' failed: ' + error);
}

async function layout(page, name, fullPage = false) {
  const problems = await page.evaluate(() => {
    const errors = [];
    const box = el => el.getBoundingClientRect();
    if (document.documentElement.scrollWidth > innerWidth) errors.push('horizontal overflow');
    for (const el of document.querySelectorAll('header, .lane, .time, .meta, .stage, footer, .details')) {
      if (el.scrollWidth > el.clientWidth + 1) errors.push('clipped ' + el.className);
    }
    for (const lane of document.querySelectorAll('.lane')) {
      const rect = sel => box(lane.querySelector(sel));
      if (rect('.time').bottom > rect('.track').top || rect('.track').bottom > rect('.meta').top ||
          rect('.meta').bottom > box(lane).bottom || rect('.count').right > rect('.state').left + 1) {
        errors.push('overlap in ' + lane.dataset.side);
      }
    }
    const rect = sel => box(document.querySelector(sel));
    if (rect('header').bottom > rect('.lanes').top || rect('.lanes').bottom > rect('footer').top ||
        rect('footer').bottom > rect('.details').top + 1) errors.push('stage overlap');
    if (innerHeight >= 740 && rect('#go').bottom > innerHeight) errors.push('Start below fold');
    return errors;
  });
  if (name) await page.screenshot({path: join(shots, name + '.png'), fullPage});
  assert.deepEqual(problems, [], name);
}

async function run(width, height, n = 2) {
  const prefix = n === 5 ? 'default' : width + 'x' + height;
  const context = await browser.newContext({viewport: {width, height},
    reducedMotion: width === 390 ? 'reduce' : 'no-preference'});
  const errors = [], workers = [], files = [];
  function record(req, res) {
    if (!req.url.startsWith('/rattle/') || req.method !== 'GET') errors.push(req.url);
    res.on('finish', () => {
      if (res.getHeader('Content-Security-Policy') !== csp || res.statusCode !== 200) errors.push(req.url);
      files.push({path: req.url.split('?')[0], bytes: Number(res.getHeader('Content-Length'))});
    });
  }
  server.on('request', record);
  try {
    const page = await context.newPage();
    context.on('request', request => {
      if (!request.url().startsWith(url) || request.method() !== 'GET') errors.push(request.url());
    });
    page.on('worker', worker => workers.push(worker.url()));
    page.on('pageerror', error => errors.push(error.message));
    page.on('console', msg => {
      if (msg.type() === 'error' || /Content Security Policy/i.test(msg.text())) errors.push(msg.text());
    });
    await page.addInitScript(() => {
      window.events = [];
      window.violations = [];
      window.downloads = {};
      addEventListener('securitypolicyviolation', e => violations.push(e.violatedDirective));
      addEventListener('race:progress', ({detail}) => events.push(detail));
      addEventListener('race:download', ({detail: d}) => {
        const file = downloads[d.name] ||= {total: d.total, samples: []};
        file.samples.push(d.loaded);
      });
    });
    const response = await page.goto(url + (n === 2 ? '?n=2' : ''));
    assert.equal(response.headers()['content-security-policy'], csp);
    await state(page, 'ready');
    await page.evaluate(() => document.fonts.ready);
    const info = await page.evaluate(async () => ({
      isolated: crossOriginIsolated, cores: navigator.hardwareConcurrency,
      today: curve_bn128.tm.workers.length, next: (await race.ready).workers,
      downloads, device: document.querySelector('#device').textContent,
      inline: document.querySelectorAll('script:not([src]),style,[style]').length
    }));
    assert.equal(info.isolated, false);
    assert.equal(info.inline, 0);
    assert.equal(info.device, info.cores + ' logical cores · Today ' + info.today + ' workers · New ' + info.next + ' workers');
    assert.equal(workers.filter(w => w === url + 'snark-worker.js').length, info.today);
    assert.equal(workers.filter(w => w === url + 'race.js').length, info.next);
    assert.equal(workers.length, info.today + info.next);
    for (const name of ['circuit2.wasm','circuit2.zkey']) {
      const {samples, total} = info.downloads[name];
      assert.equal(samples[0], 0);
      assert.equal(samples.at(-1), total);
      assert(samples.every((v,i) => !i || samples[i-1] < v));
    }

    async function raceOnce(again) {
      await page.evaluate(() => { events.length = 0; });
      const button = page.locator(again ? '#again' : '#go');
      await button.focus();
      await page.keyboard.press('Enter');
      await page.evaluate(() => {
        document.querySelector('#go').click();
        document.querySelector('#again').click();
      });
      assert(await page.locator('#go').isDisabled());
      assert(await page.locator('#again').isDisabled());
      if (!again) await layout(page, prefix + '-running');
      await state(page, 'finished');
      const events = await page.evaluate(() => window.events);
      assert.equal(events.length, n * 6);
      const measurements = {}, totals = {};
      for (const side of ['legacy', 'new']) {
        const times = [];
        for (let index = 1; index <= n; index++) {
          const group = events.splice(0, 3);
          assert(group.every(e => e.side === side && e.total === n && e.index === index));
          assert.deepEqual(group.map(e => e.phase), ['proving', 'verifying', 'verified']);
          assert.equal(group[0].elapsedMs, 0);
          assert(group[1].elapsedMs > 0);
          assert.equal(group[1].elapsedMs, group[2].elapsedMs);
          times.push(group[2].elapsedMs);
        }
        const lane = page.locator('[data-side="' + side + '"]');
        const total = times.reduce((a,b) => a+b, 0);
        assert.equal(await lane.locator('.t').textContent(), (total/1000).toFixed(2));
        assert.equal(await lane.locator('.seg.ok').count(), n);
        assert.equal(await lane.locator('.count').textContent(), n + ' of ' + n + ' verified');
        totals[side] = total;
        measurements[side] = {ms: times.map(t => +t.toFixed(1)), totalMs: +total.toFixed(1)};
      }
      const a = totals.legacy, b = totals.new;
      const multiple = (Math.max(a,b)/Math.min(a,b)).toFixed(1) + '×';
      assert.equal(await page.locator('.result .x').textContent(), multiple);
      assert.equal(await page.locator('.result').getAttribute('aria-live'), 'polite');
      assert(await page.locator('#again').isEnabled());
      await layout(page, again ? null : prefix + '-finished', n === 5);
      const data = {width, height, again, verified: 2*n, ...measurements, multiple};
      console.log(JSON.stringify(data));
      report.runs.push(data);
    }
    await layout(page, prefix + '-ready', n === 5);
    await raceOnce(false);
    if (width === 360 && n === 2) await raceOnce(true);
    assert.deepEqual(await page.evaluate(() => window.violations), []);
    assert.deepEqual(errors, []);
    for (const name of ['circuit2.wasm','circuit2.zkey']) {
      assert.equal(files.filter(f => f.path === '/rattle/' + name).length, 1);
    }
    const bytes = files.reduce((acc, f) => acc + f.bytes, 0);
    const unique = new Map(files.map(f => [f.path, f.bytes]));
    report.downloads ||= [];
    report.downloads.push({prefix, bytes, uniqueBytes: [...unique.values()].reduce((a,b) => a+b, 0)});
    report.device = info.device;
  } finally {
    server.off('request', record);
    await context.close();
  }
}

async function checkDownloads() {
  const page = await browser.newPage({viewport: {width: 360, height: 740}});
  const requested = [];
  const gate = Promise.withResolvers();
  try {
    // Point the page at a different same-origin directory. Serve identical local
    // bytes there, holding the larger response until the loading state is visible.
    await page.route('**/config.js', route => route.fulfill({
      contentType: 'text/javascript', body: "export const circuitBase = '../shared/';"
    }));
    await page.route('**/shared/*', async route => {
      const name = new URL(route.request().url()).pathname.split('/').pop();
      requested.push(name);
      if (name.endsWith('.zkey')) await gate.promise;
      await route.continue({url: url + name});
    });
    await page.goto(url);
    await page.waitForFunction(() => /Downloading [1-9]/.test(document.getElementById('status').textContent));
    assert.equal(await page.locator('#downloads').textContent(), 'Circuit 3.2 MB · Key 16.5 MB');
    assert(await page.locator('#go').isHidden());
    await layout(page, 'loading');
    gate.resolve();
    await state(page, 'ready');
    assert.deepEqual(requested.sort(), ['circuit2.wasm', 'circuit2.zkey']);
    report.sharedDirectoryChecked = true;
  } finally {
    gate.resolve();
    await page.close();
  }
}

async function checkErrors() {
  for (const [key, hint] of [['unsupported', /browser/], ['download', /Download failed/], ['memory', /out of memory/]]) {
    const page = await browser.newPage({viewport: {width: 360, height: 740}});
    try {
      if (key === 'unsupported') await page.addInitScript(() => { window.Worker = undefined; });
      if (key === 'memory') await page.addInitScript(() => {
        WebAssembly.compile = async () => { throw new RangeError('Out of memory'); };
      });
      if (key === 'download') await page.route('**/circuit2.zkey',
        route => route.fulfill({status: 200, body: 'truncated'}), {times: 1});
      await page.goto(url);
      await state(page, 'error');
      assert.match(await page.locator('#error').textContent(), hint);
      assert(await page.locator('#retry').isVisible());
      await layout(page, 'error-' + key);
      if (key === 'download') {
        await page.locator('#retry').click();
        await state(page, 'ready');
      }
    } finally {
      await page.close();
    }
  }
}

try {
  await checkDownloads();
  await checkErrors();
  for (const view of views) await run(...view);
  await run(360, 740, 5);
  report.errorsChecked = ['unsupported', 'truncated download and retry', 'allocation failure'];
  writeFileSync(join(root, 'measurements.json'), JSON.stringify(report, null, 2) + '\n');
  console.log('Passed', report.device, report.downloads);
} finally {
  await browser.close();
  server.close();
}
