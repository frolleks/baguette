const native = require('native');

const { assertPath } = require('./internal/utils.js');

exports.readFileSync = (path) => {
  assertPath(path);
  return native.readFile(path);
};

exports.statSync = (path) => {
  assertPath(path);
  const stats = native.stat(path);
  stats.isFile = () => (stats.mode & 0o170000) === 0o100000;
  stats.isDirectory = () => (stats.mode & 0o170000) === 0o040000;
  return stats;
};
