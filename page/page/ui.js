// The short browser check uses two proofs. The public race uses five.
const N = new URLSearchParams(location.search).get('n') === '2' ? 2 : 5;
const find = selector => document.querySelector(selector);
const go = find('#go'), again = find('#again'), result = find('.result');
const page = document.body.dataset;
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const lanes = {};
let frame;
find('#number').textContent = N;
for (const el of document.querySelectorAll('.lane')) {
  const track = el.querySelector('.track');
  for (let i = 0; i < N; i++) {
    const seg = document.createElement('div');
    seg.append(document.createElement('i'));
    track.append(seg);
  }
  lanes[el.dataset.side] = {
    el, time: el.querySelector('.t'), count: el.querySelector('.count'),
    state: el.querySelector('.state'), segs: [...track.children],
  };
}

function showTime(lane, ms) {
  const seconds = (ms / 1000).toFixed(2);
  lane.time.textContent = seconds;
  lane.time.parentNode.classList.toggle('long', seconds.length === 6);
  lane.time.parentNode.classList.toggle('longer', seconds.length > 6);
}

function reset() {
  result.replaceChildren();
  for (const lane of Object.values(lanes)) {
    lane.total = 0;
    showTime(lane, 0);
    lane.el.classList.remove('won');
    lane.count.classList.remove('all');
    lane.count.textContent = '0 of ' + N + ' verified';
    lane.state.textContent = '';
    for (const seg of lane.segs) seg.className = 'seg';
  }
}
reset();

addEventListener('race:progress', ({detail: {side, index, total, phase, elapsedMs}}) => {
  if (page.state !== 'running') return;
  const lane = lanes[side], seg = lane.segs[index - 1];
  cancelAnimationFrame(frame);
  if (phase === 'proving') {
    lane.state.textContent = 'Proving';
    seg.className = 'seg proving';
    const start = performance.now();
    function tick() {
      if (reduced.matches) return;
      showTime(lane, lane.total + performance.now() - start);
      frame = requestAnimationFrame(tick);
    }
    frame = requestAnimationFrame(tick);
  } else if (phase === 'verifying') {
    lane.total += elapsedMs;
    showTime(lane, lane.total);
    lane.state.textContent = 'Checking';
    seg.className = 'seg checking';
  } else if (phase === 'verified') {
    seg.className = 'seg ok';
    lane.count.textContent = index + ' of ' + total + ' verified';
    lane.count.classList.toggle('all', index === total);
    lane.state.textContent = '';
  }
});

function fail(error) {
  if (page.state === 'error') return;
  cancelAnimationFrame(frame);
  const message = String(error.message || error);
  let hint = 'Could not finish the race. Reload to try again.';
  if (/memory|allocation|out of bounds|unreachable|array buffer/i.test(message) || error instanceof RangeError) {
    hint = 'The prover may be out of memory. Close other tabs and retry.';
  } else if (/download|fetch|load.*module/i.test(message)) {
    hint = 'Download failed. Check your connection and retry.';
  } else if (/unsupported|WebAssembly.*disabled|could not start prover worker/i.test(message) || error instanceof SyntaxError) {
    hint = 'This browser needs WebAssembly and web workers. Try an updated browser.';
  } else if (/verification/i.test(message)) {
    hint = 'A proof failed verification. The race stopped.';
  }
  page.state = 'error';
  find('#loading').hidden = go.hidden = again.disabled = true;
  find('#retry').hidden = false;
  find('#error').textContent = hint;
  for (const lane of Object.values(lanes)) {
    lane.state.textContent = '';
    for (const seg of lane.segs) seg.classList.remove('proving', 'checking');
  }
}
addEventListener('race:error', event => fail(event.detail));

function finish(today, next) {
  const sum = run => {
    if (run.ms.length !== N || run.verified.length !== N || !run.verified.every(ok => ok === true)) {
      throw Error('Incomplete verification');
    }
    return run.ms.reduce((a, b) => a + b, 0);
  };
  const a = sum(today), b = sum(next);
  showTime(lanes.legacy, a);
  showTime(lanes.new, b);
  const ratio = Math.max(a, b) / Math.min(a, b);
  if (a !== b) (a > b ? lanes.new : lanes.legacy).el.classList.add('won');
  const subject = document.createElement('span');
  subject.className = 'sr';
  subject.textContent = 'All ' + 2 * N + ' proofs verified. New was ';
  const x = document.createElement('span'), label = document.createElement('span');
  x.className = 'x';
  x.textContent = ratio.toFixed(1) + '×';
  label.className = 'xl';
  label.textContent = a === b ? 'as fast' : a > b ? 'faster' : 'slower';
  result.append(subject, x, label);
  go.hidden = true;
  again.disabled = false;
  page.state = 'finished';
}

let prepared = false;
async function start() {
  if (page.state !== 'ready' && page.state !== 'finished') return;
  if (!prepared) {
    // Nothing large is fetched until the visitor asks for the race: the circuit and key are about 20 MB.
    page.state = 'loading';
    go.hidden = true;
    find('#loading').hidden = false;
    find('#status').textContent = 'Loading the provers…';
    try { await load(); } catch (error) { fail(error); return; }
    if (page.state !== 'ready') return;
    prepared = true;
  }
  page.state = 'running';
  again.disabled = go.disabled = true;
  go.hidden = false;
  go.textContent = 'Running…';
  reset();
  find('.stage').scrollIntoView();
  try {
    const today = await window.race.runLegacy(N);
    if (page.state !== 'running') return;
    const next = await window.race.runNew(N);
    if (page.state === 'running') finish(today, next);
  } catch (error) {
    fail(error);
  }
}
go.addEventListener('click', start);
again.addEventListener('click', start);

const downloads = new Map();
addEventListener('race:download', ({detail: {name, loaded, total}}) => {
  if (page.state !== 'loading') return;
  downloads.set(name, {loaded, total});
  const files = [...downloads.values()];
  const sum = key => files.reduce((acc, item) => acc + item[key], 0);
  const percent = Math.floor(100 * sum('loaded') / sum('total'));
  const status = percent === 100 ? 'Preparing proofs…' : 'Downloading ' + percent + '%';
  if (find('#status').textContent !== status) find('#status').textContent = status;
  if (loaded === 0) {
    find('#downloads').textContent = [...downloads].map(([file, {total}]) =>
      (file.endsWith('.zkey') ? 'Key ' : 'Circuit ') + (total / 1e6).toFixed(1) + ' MB').join(' · ');
  }
});

async function load() {
  window.snarkjs = (await import('./snarkjs.min.js')).default;
  await import('./race.js');
  const {workers} = await window.race.ready;
  if (page.state === 'error') return;
  const cores = navigator.hardwareConcurrency;
  const count = (n, label) => n + ' ' + label + (n === 1 ? '' : 's');
  const device = cores ? count(cores, 'logical core') : 'Core count unavailable';
  find('#device').textContent = device + ' · Today ' + count(window.curve_bn128.tm.workers.length, 'worker') +
    ' · New ' + count(workers, 'worker');
  find('#loading').hidden = true;
  page.state = 'ready';
  go.hidden = false;
}
find('#device').textContent = 'Starting downloads the circuit and proving key once, about 20 MB.';
find('#loading').hidden = true;
page.state = 'ready';
go.hidden = false;
