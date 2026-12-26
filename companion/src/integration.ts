import type { Args, State } from "./protocol.ts";

/** What an integration may ask of Smooth. All of it is about itself only. */
export interface Smooth {
  /** `code` says why, in one word of lower case and dashes; Smooth has the sentence for it. */
  state(state: State, code?: string): void;
  data(data: Args): void;
  /** Secrets are kept by Smooth, protected for this Windows account. */
  secret: {
    get(key: string): Promise<string | null>;
    set(key: string, value: string): void;
    delete(key: string): void;
  };
}

export interface Integration {
  /** `gone` is aborted when it is switched off. Everything that waits has to end with it. */
  start(smooth: Smooth, gone: AbortSignal): void | Promise<void>;
  /** One of its own actions. Throw a `Refused` to say no. */
  act(action: string, args: Args): void | Promise<void>;
}

/** Something that did not work, in one word that Smooth can explain. */
export class Refused extends Error {
  code: string;
  constructor(code: string) {
    super(code);
    this.code = code;
  }
}
