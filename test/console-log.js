const fs = require("fs");
const path = require("path");

console.log('first');
console.log('second', 2);
console.log('path', 'path2', 'path3')

console.log(path.join("aaa", "/aaaa/aaaa"))

console.log(JSON.stringify(fs.statSync(path.join(".", "test", "note.txt"))))
console.log(fs.readFileSync(path.join(".", "test", "note.txt")))
