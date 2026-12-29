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
- Rust compiler that supports the 2024 edition

```
git clone https://github.com/frolleks/baguette && cd baguette
cargo build
```

## Goals

- TypeScript support by stripping types before running
- Node.js API compatibility until I get `express` working I guess?
