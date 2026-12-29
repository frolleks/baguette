(function (native: Native) {
  'use strict';

  // --- globals ---

  function format(value: object) {
    if (typeof value !== 'object' || value === null) return String(value);
    if (value instanceof Error) return value.stack || String(value);
    try {
      return JSON.stringify(value, null, 2);
    } catch {
      return Object.prototype.toString.call(value); // circular references, BigInt
    }
  }

  // @ts-ignore Removed when the console global is fully implemented
  globalThis.console = {
    log(...args: any[]) {
      native.print(args.map(format).join(' '));
    },
  };
  globalThis.process = { cwd: () => native.cwd() };

  // --- built-in modules ---

  const builtinCache = Object.create(null);

  function loadBuiltin(name: string) {
    if (builtinCache[name]) return builtinCache[name].exports;

    const source = native.builtinSource(name);
    if (source === undefined) return null;

    const module = { exports: {} };
    builtinCache[name] = module;

    const require = (id: string) => {
      const found = id === 'internal/native' ? native : loadBuiltin(id);
      if (!found) throw new Error(`Unknown built-in '${id}' in '${name}'`);
      return found;
    };

    const fn = native.compileFunction(source, 'node:' + name);
    fn.call(module.exports, module.exports, require, module, 'node:' + name, '');
    return module.exports;
  }

  // --- finding files ---

  const dirname = (p: string) => p.slice(0, p.lastIndexOf('/')) || '/';

  function fileType(path: string) {
    try {
      const type = native.stat(path).mode & 0o170000;
      return type === 0o100000 ? 'file' : type === 0o040000 ? 'dir' : null;
    } catch {
      return null; // does not exist
    }
  }

  function tryFile(path: string) {
    for (const ext of ['', '.js', '.json']) {
      if (fileType(path + ext) === 'file') return path + ext;
    }
    return null;
  }

  function tryPath(path: string) {
    const file = tryFile(path);
    if (file) return file;
    if (fileType(path) !== 'dir') return null;

    if (fileType(path + '/package.json') === 'file') {
      const { main } = JSON.parse(native.readFile(path + '/package.json'));
      if (main) {
        const found = tryFile(path + '/' + main) || tryFile(path + '/' + main + '/index');
        if (found) return found;
      }
    }
    return tryFile(path + '/index');
  }

  function resolve(name: string, fromDir: string) {
    let found = null;
    if (name.startsWith('/')) {
      found = tryPath(name);
    } else if (/^\.\.?(\/|$)/.test(name)) {
      found = tryPath(fromDir + '/' + name);
    } else {
      for (let dir = fromDir; !found; dir = dirname(dir)) {
        found = tryPath((dir === '/' ? '' : dir) + '/node_modules/' + name);
        if (dir === '/') break;
      }
    }
    if (!found) throw new Error(`Cannot find module '${name}' from '${fromDir}'`);
    return native.realPath(found);
  }

  // --- loading files ---

  const cache = Object.create(null);

  function load(filename: string) {
    if (cache[filename]) return cache[filename].exports;

    const module = { exports: {} };
    cache[filename] = module;

    const __dirname = dirname(filename);
    const require = (name: string) => {
      const isInternal = /^(node:)?internal\//.test(name);
      const builtin = isInternal ? null : loadBuiltin(name);
      return builtin ?? load(resolve(name, __dirname));
    };

    try {
      let source = native.readFile(filename);
      if (/\.c?ts$/.test(filename)) source = native.stripTypes(source, filename);
      if (filename.endsWith('.json')) {
        module.exports = JSON.parse(source);
      } else {
        const fn = native.compileFunction(source, filename);
        fn.call(module.exports, module.exports, require, module, filename, __dirname);
      }
    } catch (err) {
      delete cache[filename];
      throw err;
    }
    return module.exports;
  }

  globalThis.__runMain = (path: string) => load(native.realPath(path));
})
