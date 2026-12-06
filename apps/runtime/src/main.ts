import { createConsoleLogger, parseLogLevel } from "./logger.js";
import { Runtime } from "./runtime.js";

const logger = createConsoleLogger(parseLogLevel(process.env.ORRERY_LOG_LEVEL));
const runtime = new Runtime({ logger, services: [] });

try {
  await runtime.start();
} catch (error) {
  logger.log("error", "Runtime failed to start", {
    errorType: error instanceof Error ? error.name : typeof error,
  });
  process.exitCode = 1;
}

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

process.once("SIGINT", () => void shutdown("SIGINT"));
process.once("SIGTERM", () => void shutdown("SIGTERM"));
