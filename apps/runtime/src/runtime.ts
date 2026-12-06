import type { Logger } from "./logger.js";

export type RuntimeState = "stopped" | "starting" | "running" | "stopping" | "failed";

export interface RuntimeService {
  readonly name: string;
  start(): Promise<void>;
  stop(): Promise<void>;
}

export interface RuntimeOptions {
  readonly services?: readonly RuntimeService[];
  readonly logger: Logger;
}

export class Runtime {
  readonly #services: readonly RuntimeService[];
  readonly #logger: Logger;
  #state: RuntimeState = "stopped";
  #operation: Promise<void> = Promise.resolve();

  constructor(options: RuntimeOptions) {
    this.#services = [...(options.services ?? [])];
    this.#logger = options.logger;

    const names = this.#services.map((service) => service.name);
    if (names.some((name) => name.trim().length === 0)) {
      throw new TypeError("Runtime service names must be non-empty");
    }
    if (new Set(names).size !== names.length) {
      throw new TypeError("Runtime service names must be unique");
    }
  }

  get state(): RuntimeState {
    return this.#state;
  }

  start(): Promise<void> {
    return this.#enqueue(() => this.#start());
  }

  stop(): Promise<void> {
    return this.#enqueue(() => this.#stop());
  }

  #enqueue(operation: () => Promise<void>): Promise<void> {
    const result = this.#operation.then(operation);
    this.#operation = result.catch(() => undefined);
    return result;
  }

  async #start(): Promise<void> {
    if (this.#state === "running") return;
    if (this.#state !== "stopped") {
      throw new Error(`Cannot start runtime while it is ${this.#state}`);
    }

    this.#state = "starting";
    this.#logger.log("info", "Runtime startup initiated", { serviceCount: this.#services.length });
    const started: RuntimeService[] = [];

    try {
      for (const service of this.#services) {
        this.#logger.log("debug", "Starting runtime service", { service: service.name });
        await service.start();
        started.push(service);
        this.#logger.log("info", "Runtime service started", { service: service.name });
      }
      this.#state = "running";
      this.#logger.log("info", "Runtime startup completed");
    } catch (startupError) {
      this.#logger.log("error", "Runtime startup failed", {
        error: startupError instanceof Error ? startupError.message : String(startupError),
      });
      const rollbackErrors: unknown[] = [];
      for (const service of started.reverse()) {
        try {
          await service.stop();
          this.#logger.log("warn", "Runtime startup rollback stopped service", { service: service.name });
        } catch (error) {
          rollbackErrors.push(error);
          this.#logger.log("error", "Runtime startup rollback failed", {
            service: service.name,
            error: error instanceof Error ? error.message : String(error),
          });
        }
      }
      this.#state = rollbackErrors.length === 0 ? "stopped" : "failed";
      if (rollbackErrors.length > 0) {
        throw new AggregateError([startupError, ...rollbackErrors], "Runtime startup failed and rollback was incomplete");
      }
      throw startupError;
    }
  }

  async #stop(): Promise<void> {
    if (this.#state === "stopped") return;
    if (this.#state !== "running" && this.#state !== "failed") {
      throw new Error(`Cannot stop runtime while it is ${this.#state}`);
    }

    this.#state = "stopping";
    this.#logger.log("info", "Runtime shutdown initiated");
    const errors: unknown[] = [];

    for (const service of [...this.#services].reverse()) {
      try {
        await service.stop();
        this.#logger.log("info", "Runtime service stopped", { service: service.name });
      } catch (error) {
        errors.push(error);
        this.#logger.log("error", "Runtime service shutdown failed", {
          service: service.name,
          error: error instanceof Error ? error.message : String(error),
        });
      }
    }

    this.#state = errors.length === 0 ? "stopped" : "failed";
    if (errors.length > 0) {
      throw new AggregateError(errors, "One or more runtime services failed to stop");
    }
    this.#logger.log("info", "Runtime shutdown completed");
  }
}
