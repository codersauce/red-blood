#!/usr/bin/env node
// A line comment
import fs, { readFile as read } from "node:fs";
/** Doc block */
const LIMIT = 1e3, pattern = /a[b-z]+\/(?<name>\d)/gi;
let text = `total ${LIMIT + 1} of ${fs.name}`;

export default class Store extends Map {
  #hidden = null;
  static count = 0;

  constructor(name, { size = 4, ...rest } = {}) {
    super();
    this.name = name;
    this.#hidden = [size, rest];
  }

  get size() { return this.#hidden?.length ?? 0; }

  async *walk(first, [second, third]) {
    for await (const item of first) {
      if (item === undefined || !second) continue;
      yield item;
    }
  }
}

function add(a, b = 2, ...others) {
  try {
    switch (typeof a) {
      case "number":
        return a + b;
      default:
        throw new TypeError('not a \'number\'\n');
    }
  } catch (error) {
    console.error(error.message);
  } finally {
    delete others[0];
  }
}

const arrow = (x) => ({ x, "quoted-key": [1, , 3], [text]: true });
const later = function named(callback) { setTimeout(() => callback(arrow), 10); };
window.addEventListener("load", later);
module.exports = { add, later };
