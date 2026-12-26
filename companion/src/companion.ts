// Hands messages to the integrations that are switched on. Knows nothing of pipes, so that it can be tried without one.
import { type Integration, Refused, type Smooth } from "./integration.ts";
import { type FromSmooth, type ToSmooth } from "./protocol.ts";

const PATIENCE = 10_000;

export class Companion {
  #make: { [name: string]: () => Integration };
  #send: (m: ToSmooth) => void;
  #on = new Map<string, { it: Integration; gone: AbortController }>();
  #asked = new Map<number, (v: string | null) => void>();
  #next = 1;

  constructor(make: { [name: string]: () => Integration }, send: (m: ToSmooth) => void) {
    this.#make = make;
    this.#send = send;
  }

  take(m: FromSmooth): void {
    switch (m.type) {
      case "welcome":
        m.on.forEach(n => this.#enable(n));
        break;
      case "enable":
        this.#enable(m.name);
        break;
      case "disable":
        this.#disable(m.name);
        break;
      case "action":
        void this.#act(m);
        break;
      case "secret":
        this.#asked.get(m.id)?.(m.value);
        this.#asked.delete(m.id);
        break;
      case "ping":
        this.#send({ type: "pong", id: m.id });
        break;
      case "bye":
        this.stop();
        break;
    }
  }
  stop(): void {
    [...this.#on.keys()].forEach(n => this.#disable(n));
  }

  #enable(name: string): void {
    if (this.#on.has(name)) return;
    if (!Object.hasOwn(this.#make, name)) return this.#send({ type: "state", name, state: "error", code: "unknown-integration" });
    const it = this.#make[name]!();
    const gone = new AbortController();
    this.#on.set(name, { it, gone });
    const smooth = this.#smooth(name, gone.signal);
    // One that fails must not take the others with it.
    Promise.try(() => it.start(smooth, gone.signal)).catch(e => smooth.state("error", code(e)));
  }
  #disable(name: string): void {
    const was = this.#on.get(name);
    if (!was) return;
    this.#on.delete(name);
    was.gone.abort();
    this.#send({ type: "state", name, state: "off" });
  }
  async #act(m: Extract<FromSmooth, { type: "action" }>): Promise<void> {
    try {
      const on = this.#on.get(m.name);
      if (!on) throw new Refused("switched-off");
      await on.it.act(m.action, m.args);
      this.#send({ type: "result", id: m.id, ok: true });
    } catch (e) {
      this.#send({ type: "result", id: m.id, ok: false, code: code(e) });
    }
  }
  #smooth(name: string, gone: AbortSignal): Smooth {
    const send = (m: ToSmooth) => {
      if (!gone.aborted) this.#send(m);
    };
    return {
      state: (state, code) => send({ type: "state", name, state, ...(code ? { code } : {}) }),
      data: data => send({ type: "data", name, data }),
      secret: {
        get: key =>
          new Promise((done, fail) => {
            const id = this.#next++;
            const timer = setTimeout(() => {
              this.#asked.delete(id);
              fail(new Refused("no-answer"));
            }, PATIENCE);
            this.#asked.set(id, v => {
              clearTimeout(timer);
              done(v);
            });
            send({ type: "secret-get", id, name, key });
          }),
        set: (key, value) => send({ type: "secret-set", name, key, value }),
        delete: key => send({ type: "secret-delete", name, key }),
      },
    };
  }
}

/** Never the text of an error: it may hold an address or a token. */
const code = (e: unknown): string => (e instanceof Refused ? e.code : "failed");
