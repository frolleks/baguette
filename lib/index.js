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

  const builtins = { fs };
  const cache = {};
  const dirname = (p) => p.slice(0, p.lastIndexOf('/')) || '/';

  function load(filename) {
    if (cache[filename]) return cache[filename].exports;

    const module = { exports: {} };
    cache[filename] = module;

    const __dirname = dirname(filename);
    const require = (name) => {
      if (Object.hasOwn(builtins, name)) return builtins[name];
      const path = name.startsWith('/') ? name : __dirname + '/' + name;
      return load(native.realPath(path));
    };

    try {
      const fn = native.compileFunction(native.readFile(filename), filename);
      fn.call(module.exports, module.exports, require, module, filename, __dirname);
    } catch (err) {
      delete cache[filename];
      throw err;
    }
    return module.exports;
  }

  globalThis.__runMain = (path) => load(native.realPath(path));
  globalThis.console = console;
  globalThis.fs = fs;
  globalThis.path = path;
  globalThis.process = process;
})
