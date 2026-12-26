// Says what time it is. It uses no internet: with it one can see the companion start, fall over and come back.
import { type Integration, Refused, type Smooth } from "../integration.ts";
import type { Args } from "../protocol.ts";

export class Test implements Integration {
  #smooth: Smooth | undefined;
  start(smooth: Smooth): void {
    this.#smooth = smooth;
    smooth.state("ready");
  }
  act(action: string, _: Args): void {
    if (action !== "time") throw new Refused("unknown-action");
    const now = new Date();
    this.#smooth?.data({ time: [now.getHours(), now.getMinutes(), now.getSeconds()].map(n => String(n).padStart(2, "0")).join(":") });
  }
}
