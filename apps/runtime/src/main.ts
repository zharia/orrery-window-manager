import { createConsoleLogger, parseLogLevel } from "./logger.js";
import { Runtime } from "./runtime.js";

const logger = createConsoleLogger(parseLogLevel(process.env.ORRERY_LOG_LEVEL));
const runtime = new Runtime({ logger, services: [] });

let shutdownPromise: Promise<void> | undefined;

const shutdown = (signal: NodeJS.Signals): Promise<void> => {
  if (shutdownPromise) return shutdownPromise;

  logger.log("info", "Shutdown signal received", { signal });
  shutdownPromise = runtime.stop().catch((error: unknown) => {
    logger.log("error", "Runtime shutdown failed", {
      errorType: error instanceof Error ? error.name : typeof error,
    });
    process.exitCode = 1;
  });
  return shutdownPromise;
};

// Install signal handlers before startup: a slow or blocked service must still
// be stoppable, and Runtime serialises this stop behind any in-flight start.
process.once("SIGINT", () => void shutdown("SIGINT"));
process.once("SIGTERM", () => void shutdown("SIGTERM"));

try {
  await runtime.start();
} catch (error) {
  logger.log("error", "Runtime failed to start", {
    errorType: error instanceof Error ? error.name : typeof error,
  });
  process.exitCode = 1;

  // Runtime.start() rolls back attempted services. If rollback itself failed,
  // retry the retained cleanup set once before allowing the process to exit.
  if (runtime.state === "failed") {
    await runtime.stop().catch((cleanupError: unknown) => {
      logger.log("error", "Runtime cleanup after startup failure failed", {
        errorType: cleanupError instanceof Error ? cleanupError.name : typeof cleanupError,
      });
    });
  }
}
