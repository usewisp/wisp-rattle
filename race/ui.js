import './race.js';

const count = 5;
const main = document.querySelector('main');
main.innerHTML = `
  <header>
    <div>
      <p class="label">Circuit 2 · Groth16</p>
      <h1>Proof race</h1>
    </div>
    <button disabled>Start</button>
  </header>
  <p id="status" role="status">Preparing a disposable witness…</p>
  <div class="columns"></div>
  <footer>Both sides run together. Timers count proving time only. Each tick means snarkjs verified the proof.</footer>
`;

const button = main.querySelector('button');
const status = main.querySelector('#status');
const seconds = ms => (ms / 1000).toFixed(2) + ' s';

function column(side, title) {
  const section = document.createElement('section');
  section.id = side;
  section.innerHTML = `
    <h2>${title}</h2>
    <div class="time"></div>
    <div class="progress"><span></span><span></span></div>
    <ol></ol>
  `;
  main.querySelector('.columns').append(section);
  const timer = section.querySelector('.time');
  const [phase, counter] = section.querySelectorAll('.progress span');
  const list = section.querySelector('ol');
  let completed, frame;
  function reset() {
    completed = 0;
    timer.textContent = seconds(0);
    phase.textContent = 'Waiting';
    counter.textContent = `0 / ${count}`;
    list.replaceChildren(...Array.from({length: count}, (_, i) => {
      const row = document.createElement('li');
      row.innerHTML = `<span>Proof ${i + 1}</span><span>—</span>`;
      return row;
    }));
  }
  reset();
  return {
    reset,
    stop() { cancelAnimationFrame(frame); },
    update(event) {
      const {index, elapsedMs} = event;
      const row = list.children[index - 1];
      if (event.phase === 'proving') {
        phase.textContent = 'Proving';
        const start = performance.now();
        function draw() {
          timer.textContent = seconds(completed + performance.now() - start);
          frame = requestAnimationFrame(draw);
        }
        draw();
      } else if (event.phase === 'verifying') {
        this.stop();
        phase.textContent = 'Verifying';
        completed += elapsedMs;
        timer.textContent = seconds(completed);
      } else if (event.phase === 'verified') {
        row.lastElementChild.innerHTML = `${seconds(elapsedMs)} <b aria-label="Verified">✓</b>`;
        counter.textContent = `${index} / ${count}`;
        if (index === count) phase.textContent = 'Complete';
      } else {
        phase.textContent = 'Failed';
      }
    },
  };
}

const columns = {legacy: column('legacy', 'snarkjs'), new: column('new', 'WASM prover')};
const progress = ({detail}) => columns[detail.side].update(detail);
function failed(error) {
  status.textContent = error.message;
  button.disabled = true;
}

window.race.ready.then(() => {
  button.disabled = false;
  status.textContent = `One witness · ${count} proofs per side`;
}).catch(failed);

button.onclick = async () => {
  button.disabled = true;
  for (const col of Object.values(columns)) col.reset();
  status.textContent = 'Race in progress…';
  window.addEventListener('race:progress', progress);
  try {
    const results = await Promise.all([window.race.runLegacy(count), window.race.runNew(count)]);
    const total = results.flatMap(result => result.verified).filter(Boolean).length;
    status.textContent = `All ${total} proofs verified`;
    button.disabled = false;
  } catch (error) {
    failed(error);
  } finally {
    window.removeEventListener('race:progress', progress);
    for (const col of Object.values(columns)) col.stop();
  }
};
