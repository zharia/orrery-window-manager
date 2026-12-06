import type { Logger } from "./logger.js";

export type RuntimeState = "stopped" | "starting" | "running" | "stopping" | "failed";

export interface RuntimeService {
  readonly name: string;
  start(): Promise<void>;
  /** Must tolerate cleanup after partial startup and be safe to retry. */
  stop(): Promise<void>;
}

export interface RuntimeOptions {
  readonly services?: readonly RuntimeService[];
  readonly logger: Logger;
}

export interface RuntimeHealth {
  readonly state: RuntimeState;
  readonly serviceCount: number;
  readonly activeServices: readonly string[];
  readonly pendingCleanupServices: readonly string[];
}

export class Runtime {
  readonly #services: readonly RuntimeService[];
  readonly #logger: Logger;
  #activeServices: RuntimeService[] = [];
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

  get health(): RuntimeHealth {
    const activeServices = this.#activeServices.map((service) => service.name);
    return Object.freeze({
      state: this.#state,
      serviceCount: this.#services.length,
      activeServices: Object.freeze(activeServices),
      pendingCleanupServices: Object.freeze(this.#state === "failed" ? [...activeServices] : []),
    });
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
    const attempted: RuntimeService[] = [];

    try {
      for (const service of this.#services) {
        attempted.push(service);
        this.#logger.log("debug", "Starting runtime service", { service: service.name });
        await service.start();
        this.#logger.log("info", "Runtime service started", { service: service.name });
      }
      this.#activeServices = [...attempted];
      this.#state = "running";
      this.#logger.log("info", "Runtime startup completed");
    } catch (startupError) {
      this.#logger.log("error", "Runtime startup failed", {
        errorType: startupError instanceof Error ? startupError.name : typeof startupError,
      });
      const remaining: RuntimeService[] = [];
      const rollbackErrors: unknown[] = [];
      for (const service of attempted.reverse()) {
        try {
          await service.stop();
          this.#logger.log("warn", "Runtime startup rollback stopped service", { service: service.name });
        } catch (error) {
          remaining.push(service);
          rollbackErrors.push(error);
          this.#logger.log("error", "Runtime startup rollback failed", {
            service: service.name,
            errorType: error instanceof Error ? error.name : typeof error,
          });
        }
      }
      this.#activeServices = remaining.reverse();
      this.#state = remaining.length === 0 ? "stopped" : "failed";
      if (remaining.length > 0) {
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
    const remaining: RuntimeService[] = [];
    const stopErrors: unknown[] = [];

    for (const service of [...this.#activeServices].reverse()) {
      try {
        await service.stop();
        this.#logger.log("info", "Runtime service stopped", { service: service.name });
      } catch (error) {
        remaining.push(service);
        stopErrors.push(error);
        this.#logger.log("error", "Runtime service shutdown failed", {
          service: service.name,
          errorType: error instanceof Error ? error.name : typeof error,
        });
      }
    }

    this.#activeServices = remaining.reverse();
    this.#state = remaining.length === 0 ? "stopped" : "failed";
    if (remaining.length > 0) {
      throw new AggregateError(stopErrors, "One or more runtime services failed to stop");
    }
    this.#logger.log("info", "Runtime shutdown completed");
  }
}
