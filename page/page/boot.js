// Keep the fallback readable even in browsers that cannot parse ES modules.
(function () {
  function stop(message) {
    document.body.dataset.state = 'error';
    document.getElementById('loading').hidden = true;
    document.getElementById('retry').hidden = false;
    document.getElementById('error').textContent = message;
  }
  var script = document.createElement('script');
  if (!('noModule' in script) || !window.WebAssembly || !WebAssembly.compile ||
      !window.Worker || !window.BigInt || !window.ReadableStream ||
      !window.crypto || !crypto.getRandomValues) {
    stop('This browser needs WebAssembly and web workers. Try an updated browser.');
    return;
  }
  document.getElementById('status').textContent = 'Loading the provers…';
  script.type = 'module';
  script.src = './ui.js';
  script.onerror = function () { stop('Download failed. Check your connection and retry.'); };
  document.head.appendChild(script);
}());
