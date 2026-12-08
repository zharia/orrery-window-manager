import type {
  SceneSessionEpochReserveCommandV1,
  SceneSessionEpochRetireCommandV1,
} from "@orrery/contracts";
import { SceneSessionEpochService } from "./scene-session-epoch.js";

export type HyrxRequestHandler = (request: unknown) => Promise<unknown>;
export type HyrxHandlerRegistration = () => Promise<void>;

/**
 * Narrow request/reply port expected from the supported Hyrx runtime binding.
 *
 * This is an ORRERY-side adapter contract, not an implementation of Hyrx
 * transport. A concrete Hyrx binding must supply registration, authenticated
 * peer metadata, request correlation, deadlines and unregister semantics.
 */
export interface HyrxRequestReplyEndpoint {
  registerRequestHandler(
    messageType: string,
    handler: HyrxRequestHandler,
  ): Promise<HyrxHandlerRegistration>;
}

/**
 * Lifecycle-managed binding of the Node-owned epoch service to Hyrx.
 *
 * Registration is transactional from the runtime's perspective: if the
 * second route fails to register, the first is unregistered before start
 * rejects. stop() attempts every unregister and retains failed registrations
 * so Runtime's cleanup retry can finish them.
 */
export class SceneSessionEpochHyrxBinding {
  readonly name = "scene-session-epoch-hyrx";
  readonly #endpoint: HyrxRequestReplyEndpoint;
  readonly #service: SceneSessionEpochService;
  readonly #registrations: HyrxHandlerRegistration[] = [];
  #started = false;

  constructor(endpoint: HyrxRequestReplyEndpoint, service: SceneSessionEpochService) {
    this.#endpoint = endpoint;
    this.#service = service;
  }

  async start(): Promise<void> {
    if (this.#started) return;
    if (this.#registrations.length > 0) {
      throw new Error("Cannot start Hyrx binding while cleanup is pending");
    }

    try {
      this.#registrations.push(await this.#endpoint.registerRequestHandler(
        "scene.session.epoch.reserve",
        (request) => this.#service.handleReserve(request as SceneSessionEpochReserveCommandV1),
      ));
      this.#registrations.push(await this.#endpoint.registerRequestHandler(
        "scene.session.epoch.retire",
        (request) => this.#service.handleRetire(request as SceneSessionEpochRetireCommandV1),
      ));
      this.#started = true;
    } catch (startupError) {
      const cleanupErrors: unknown[] = [];
      for (const unregister of [...this.#registrations].reverse()) {
        try {
          await unregister();
          this.#registrations.pop();
        } catch (cleanupError) {
          cleanupErrors.push(cleanupError);
        }
      }
      if (cleanupErrors.length > 0) {
        throw new AggregateError(
          [startupError, ...cleanupErrors],
          "Hyrx epoch binding startup failed and route rollback was incomplete",
        );
      }
      throw startupError;
    }
  }

  async stop(): Promise<void> {
    if (!this.#started && this.#registrations.length === 0) return;
    const errors: unknown[] = [];
    while (this.#registrations.length > 0) {
      const unregister = this.#registrations[this.#registrations.length - 1]!;
      try {
        await unregister();
        this.#registrations.pop();
      } catch (error) {
        errors.push(error);
        // Continue trying the other route; preserve the failed registration.
        const failed = this.#registrations.pop()!;
        this.#registrations.unshift(failed);
      }
      // If the same failed registration has rotated to the front, do not
      // retry it in this pass; Runtime may retry stop() after remediation.
      if (errors.length > 0 && this.#registrations.length > 0
        && this.#registrations[0] === unregister) break;
    }
    this.#started = this.#registrations.length > 0;
    if (errors.length > 0) {
      throw new AggregateError(errors, "One or more Hyrx epoch routes failed to unregister");
    }
  }
}
