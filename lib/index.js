"use strict";

function normalize(path) {
  if (path === '') return '.';
  const absolute = path.startsWith('/');
  const trailing = path.endsWith('/');
  const out = [];

  for (const part of path.split('/')) {
    if (part === '' || part === '.') continue; // '' comes from extra slashes
    if (part !== '..') out.push(part);
    else if (out.length && out.at(-1) !== '..') out.pop();
    else if (!absolute) out.push('..');
  }

  let result = out.join('/');
  if (!result && !absolute) result = '.';
  if (result && trailing) result += '/';
  return absolute ? '/' + result : result;
}

function assertPath(path) {
  if (typeof path !== 'string') throw new TypeError('path must be a string');
}

(function (native) {
  const console = {
    log(...args) {
      native.print(args.map(String).join(' '));
    }
  }

  const fs = {
    readFileSync(path) {
      assertPath(path)
      return native.readFile(path);
    },
    statSync(path) {
      assertPath(path)
      return native.stat(path);
    },
  };

  const path = {
    join(...args) {
      const path = args.map(String).join('/');
      assertPath(path)

      return normalize(path)
    }
  }

  const process = { cwd: () => native.cwd() };

  globalThis.console = console;
  globalThis.fs = fs;
  globalThis.path = path;
  globalThis.process = process;
})
