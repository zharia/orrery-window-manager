import { PROTOCOL_VERSION } from "@orrery/contracts";
export class Runtime {
  #started = false;
  async start(): Promise<void> { if (this.#started) return; this.#started = true; process.stdout.write(`ORRERY runtime scaffold (protocol v${PROTOCOL_VERSION})\n`); }
  async stop(): Promise<void> { if (!this.#started) return; this.#started = false; }
}
const runtime = new Runtime();
await runtime.start();
const shutdown = async (): Promise<void> => { await runtime.stop(); process.exitCode = 0; };
process.once("SIGINT", () => void shutdown());
process.once("SIGTERM", () => void shutdown());
