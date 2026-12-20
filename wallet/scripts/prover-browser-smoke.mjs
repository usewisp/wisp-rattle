// The lab page of a built wallet (vite build --mode development, WISP_NEW_PROVER=1 for the candidate) in real Chromium:
// create a test vault, run the SDK's real deposit and withdrawal proofs through the engine worker, and report which prover
// produced them. The page's own checks (independent verification of each serialized proof, tampered amount rejected) must pass.
//   node scripts/prover-browser-smoke.mjs <origin> <expected: new|sdk>
import assert from 'node:assert/strict';
import { chromium } from 'playwright';
const [, , origin, expected] = process.argv;
const browser = await chromium.launch({ headless: true, executablePath: process.env.WISP_CHROMIUM || `${process.env.HOME}/.cache/ms-playwright/chromium-1243/chrome-linux64/chrome`, args: ['--no-sandbox'] });
const errors = [], external = [], workers = [];
try {
  const page = await (await browser.newContext()).newPage();
  page.on('pageerror', e => errors.push(e.message)); page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  page.on('request', r => { if (/^https?:/.test(r.url()) && new URL(r.url()).origin !== origin) external.push(r.url()); });
  page.on('worker', w => workers.push(w.url().split('/').pop()));
  assert.equal((await page.goto(origin + '/')).status(), 200);
  await page.locator('#status').filter({ hasText: 'Worker ready' }).waitFor();
  await page.locator('#password').fill('browser-test-password'); await page.locator('#create').click();
  await page.locator('#status').filter({ hasText: 'Test vault created' }).waitFor();
  const runs = [];
  for (let i = 0; i < 3; i++) {
    await page.locator('#prove').click();
    await page.locator('#status').filter({ hasText: 'Mainnet acceptance remains untested' }).waitFor({ timeout: 240000 });
    const proof = JSON.parse(await page.locator('#results').textContent());
    assert.equal(proof.realProofsGenerated, 3); assert.equal(proof.broadcast, false);
    runs.push(proof.prover); await page.locator('#status').evaluate(e => { e.textContent = ''; });
  }
  const last = runs.at(-1); assert.equal(last.build, expected, 'build flag');
  if (expected === 'new') { assert.equal(last.candidate, 9, `candidate proofs ${JSON.stringify(last)}`); assert.equal(last.fallback, 0, `fallbacks ${JSON.stringify(last.reasons)}`);
    // the pool must really have run: the size it reports is the policy's size for this machine, it did not fall back to one
    // instance, and the browser started that many stage workers
    const want = Math.max(1, Math.min(4, await page.evaluate(() => navigator.hardwareConcurrency || 1))), stages = workers.filter(w => /prover-stage-worker/.test(w)).length;
    assert.equal(last.last?.workers, want, `pool size ${JSON.stringify(last.last)}`); assert.equal(last.last?.poolFailed, false, 'pool fell back to one instance');
    if (want > 1) assert.ok(stages >= want, `stage workers started: ${stages}, wanted ${want}`); assert.equal(last.state, 'new', 'switch state'); }
  else { assert.equal(last.candidate, 0); assert.equal(last.fallback, 0); }
  assert.deepEqual(external, [], 'requests left the origin'); assert.deepEqual(errors, [], 'page errors');
  console.log(JSON.stringify({ expected, roundTripMs: runs.map(r => r.ms), stats: { candidate: last.candidate, fallback: last.fallback, reasons: last.reasons }, state: last.state, lastProof: last.last, workers: [...new Set(workers.map(w => w.replace(/-[\w-]{8}\.js$/, '')))].slice(0, 12) }));
} finally { await browser.close(); }
