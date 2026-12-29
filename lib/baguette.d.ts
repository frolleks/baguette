/** Fields returned by `native.stat`. Times are in milliseconds. */
interface NativeStats {
  dev: number;
  ino: number;
  mode: number;
  nlink: number;
  uid: number;
  gid: number;
  size: number;
  mtimeMs: number;
}

interface Module {
  exports: any;
}

/** A CJS file compiled into a function. */
type CompiledModule = (
  this: unknown,
  exports: any,
  require: (id: string) => any,
  module: Module,
  __filename: string,
  __dirname: string,
) => void;

/** Functions implemented in Rust. */
interface Native {
  /** Writes `text` and a newline to stdout. */
  print(text: string): void;

  /** Reads a file as UTF-8. Throws if it can't be read. */
  readFile(path: string): string;

  /** Follows symlinks. Throws if the path doesn't exist. */
  stat(path: string): NativeStats;

  /** Returns the absolute path with symlinks resolved. Throws if it doesn't exist. */
  realPath(path: string): string;

  /** Returns the current working directory. */
  cwd(): string;

  /** Compiles CJS source. Throws a SyntaxError if the source is invalid. */
  compileFunction(source: string, filename: string): CompiledModule;

  /** Returns the source of a built-in module, or undefined if there is none. */
  builtinSource(name: string): string | undefined;

  /** Removes TypeScript types. Throws a SyntaxError on unsupported syntax. */
  stripTypes(source: string, filename: string): string;
}

// Variables that the loader passes to every built-in module.

// FIXME: this shouldn't be exposed to the user
declare function require(id: 'internal/native'): Native;
declare function require(id: string): any;
declare const module: Module;
declare const exports: any;

// @ts-ignore Removed when the console global is fully implemented.
declare var console: { log(...args: unknown[]): void };
declare var process: { cwd(): string };
declare var __runMain: (path: string) => void;
