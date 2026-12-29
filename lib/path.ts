const native = require('internal/native');
const { assertPath, normalize } = require('internal/utils');

function join(...parts: string[]) {
  parts.forEach(assertPath);
  return normalize(parts.filter((part) => part !== '').join('/'));
}

function resolve(...parts: string[]) {
  parts.forEach(assertPath);
  let result = '';
  for (const part of parts.reverse()) {
    if (part === '') continue;
    result = result ? part + '/' + result : part;
    if (part.startsWith('/')) break;
  }
  if (!result.startsWith('/')) result = native.cwd() + '/' + result;
  result = normalize(result);
  return result.length > 1 && result.endsWith('/') ? result.slice(0, -1) : result;
}

module.exports = { normalize, join, resolve };
