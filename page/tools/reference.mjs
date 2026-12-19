import {createRequire} from 'node:module';
import {homedir} from 'node:os';
import {join} from 'node:path';

// Use local packages or NODE_PATH first, then the shared reference installation.
const require = createRequire(import.meta.url);
export function reference(name) {
  return require.resolve(name, {paths: [import.meta.dirname, ...(process.env.NODE_PATH ? process.env.NODE_PATH.split(':') : [])]});
}
