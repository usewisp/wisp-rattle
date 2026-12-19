import {createServer} from 'node:http';
import {createReadStream, readdirSync, statSync} from 'node:fs';
import {join, extname} from 'node:path';
import {once} from 'node:events';

export const csp = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const types = {
  '.js': 'text/javascript', '.mjs': 'text/javascript', '.html': 'text/html; charset=utf-8',
  '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2',
  '.wasm': 'application/wasm', '.zkey': 'application/octet-stream',
};

export async function serve(port = 0) {
  const dir = join(import.meta.dirname, '../dist');
  const files = new Map();
  for (const entry of readdirSync(dir, {withFileTypes: true})) {
    if (entry.isFile()) files.set('/rattle/' + entry.name, join(dir, entry.name));
  }
  const server = createServer((req, res) => {
    res.setHeader('Content-Security-Policy', csp);
    res.setHeader('X-Content-Type-Options', 'nosniff');
    res.setHeader('Cache-Control', 'no-cache');
    if (!['GET', 'HEAD'].includes(req.method)) return res.writeHead(405).end();
    const path = req.url.split('?')[0];
    if (path === '/rattle') return res.writeHead(308, {location: '/rattle/'}).end();
    const file = files.get(path === '/rattle/' ? path + 'index.html' : path);
    if (!file) return res.writeHead(404).end();
    res.setHeader('Content-Type', types[extname(file)] || 'text/plain; charset=utf-8');
    res.setHeader('Content-Length', statSync(file).size);
    if (req.method === 'HEAD') return res.end();
    const stream = createReadStream(file);
    stream.on('error', () => res.destroy());
    res.on('close', () => stream.destroy());
    stream.pipe(res);
  });
  server.listen(port, '127.0.0.1');
  await once(server, 'listening');
  return {server, url: 'http://127.0.0.1:' + server.address().port + '/rattle/'};
}

if (import.meta.main) console.log((await serve(Number(process.argv[2] || 0))).url);
