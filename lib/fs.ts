const native = require('internal/native');
const { assertPath } = require('internal/utils');

const readFileSync = (path: string) => {
  assertPath(path);
  return native.readFile(path);
};

const statSync = (path: string) => {
  assertPath(path);
  const stats = native.stat(path);
  return stats;
};

module.exports = { readFileSync, statSync };
