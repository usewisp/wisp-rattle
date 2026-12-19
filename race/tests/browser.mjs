import assert from 'node:assert/strict';
import {launch} from '../tools/browser.mjs';
import {options, serve} from '../tools/serve.mjs';

const files = options();

async function test(isolated, workers) {
  const {server, url} = await serve({...files, isolated});
  try {
    const browser = await launch();
    try {
      const page = await browser.newPage();
      const errors = [], requests = [];
      page.on('pageerror', error => errors.push(error.message));
      page.on('request', req => requests.push(new URL(req.url()).pathname));
      await page.goto(url + '?workers=' + workers);
      const info = await page.evaluate(async () => {
        const {workers} = await race.ready;
        window.progress = [];
        window.addEventListener('race:progress', e => progress.push(e.detail));
        return {isolated: crossOriginIsolated, shared: typeof SharedArrayBuffer, workers};
      });
      assert.deepEqual(info, {isolated, shared: isolated ? 'function' : 'undefined', workers});
      if (isolated) {
        const checks = await page.evaluate(async () => {
          const a = await race.runLegacy(2);
          const b = await race.runNew(2);
          const verify = result => race.verify(result.proof, result.publicSignals);
          return [
            ...a.verified, ...b.verified,
            await verify(a), await verify(b),
            JSON.stringify(a.publicSignals) === JSON.stringify(b.publicSignals),
            a.ms.length === 2 && b.ms.length === 2 && [...a.ms, ...b.ms].every(t => t > 0),
          ];
        });
        assert.deepEqual(checks, Array(8).fill(true));
      } else {
        await page.getByRole('button', {name: 'Start'}).click();
        await page.waitForFunction(() => document.querySelector('#status').textContent ===
          'All 10 proofs verified', null, {timeout: 120000});
        for (const side of ['legacy', 'new']) {
          assert.equal(await page.locator('#' + side + ' b').count(), 5);
        }
      }

      const events = await page.evaluate(() => progress);
      const total = isolated ? 2 : 5;
      for (const side of ['legacy', 'new']) {
        const own = events.filter(e => e.side === side);
        assert.equal(own.length, total * 3);
        for (let i = 0; i < total; i++) {
          const batch = own.slice(3 * i, 3 * i + 3);
          assert.ok(batch.every(e => e.index === i + 1 && e.total === total));
          assert.deepEqual(batch.map(e => e.phase), ['proving', 'verifying', 'verified']);
          assert.equal(batch[0].elapsedMs, 0);
          assert.ok(batch[1].elapsedMs > 0);
          assert.equal(batch[1].elapsedMs, batch[2].elapsedMs);
        }
      }
      for (const path of ['/circuit2.wasm', '/circuit2.zkey']) {
        assert.equal(requests.filter(p => p === path).length, 1);
      }
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({...info, proofs_verified: total * 2}));
    } finally {
      await browser.close();
    }
  } finally {
    server.close();
  }
}

await test(false, 3);
await test(true, 1);
