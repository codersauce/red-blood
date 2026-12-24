import type { Reader } from "./reader";

export interface Options<T extends object = {}> {
  readonly name: string;
  size?: number;
  [key: string]: unknown;
  run(input: T): Promise<void>;
}

type Pair<A, B> = [first: A, second?: B] | null;
enum Color { Red = 1, Green = "green" }
declare module "x" { export const y: number; }

@decorate("store")
export abstract class Store<T> implements Reader {
  private readonly items: Map<string, T> = new Map();
  protected static count = 0;

  constructor(public name: string, private limit?: number) {}

  abstract load(key: string): T | undefined;

  async save(key: string, value: T): Promise<boolean> {
    // keep it
    if (this.items.size >= (this.limit ?? 10)) return false;
    this.items.set(key, value as T);
    return true;
  }
}

namespace Tools {
  export function pick<T, K extends keyof T>(value: T, ...keys: K[]): Pick<T, K> {
    const result = {} as Pick<T, K>;
    for (const key of keys) result[key] = value[key]!;
    return result;
  }
}

const isText = (value: unknown): value is string => typeof value === "string";
let color: Color = Color.Red satisfies Color;
