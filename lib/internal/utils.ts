function assertPath(path: string) {
  if (typeof path !== 'string') throw new TypeError('path must be a string');
}

function normalize(path: string) {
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

module.exports = { assertPath, normalize };
