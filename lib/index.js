(function (native) {
  class Console {
    log(...args) {
      native.print(args.map(String).join(' '));
    }
  }

  const fs = {
    readFileSync(path) {
      if (typeof path !== 'string') throw new TypeError('path must be a string');
      return native.readFile(path);
    },
  };

  globalThis.console = new Console();
  globalThis.fs = fs;
})
