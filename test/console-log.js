console.log('first');
console.log('second', 2);
console.log('path', 'path2', 'path3')

console.log(path.join("aaa", "/aaaa/aaaa"))

console.log(fs.statSync(path.join(".", "note.txt")).dev)
console.log(fs.readFileSync(path.join(".", "note.txt")))
