# baguette

it runs JavaScript

## Install

```
cargo install --git https://github.com/frolleks/baguette
```

## Usage

```
baguette index.js
```

## Build

reqs:
- Rust compiler that supports the 2024 edition or Nix

```
git clone https://github.com/frolleks/baguette && cd baguette
cargo build
```

### Nix

```
git clone https://github.com/frolleks/baguette && cd baguette
nix develop # so you dont have to install the Rust toolchain externally
cargo build
```

## Goals

- TypeScript support by stripping types before running
- Node.js API compatibility until I get `express` working I guess?
