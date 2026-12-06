export type LogLevel = "debug" | "info" | "warn" | "error";

export interface Logger {
  log(level: LogLevel, message: string, fields?: Readonly<Record<string, unknown>>): void;
}

const LEVEL_ORDER: Readonly<Record<LogLevel, number>> = {
  debug: 10,
  info: 20,
  warn: 30,
  error: 40,
};

export function parseLogLevel(value: string | undefined): LogLevel {
  const candidate = value ?? "info";
  if (candidate === "debug" || candidate === "info" || candidate === "warn" || candidate === "error") {
    return candidate;
  }
  throw new TypeError(`Invalid ORRERY_LOG_LEVEL: ${candidate}`);
}

export function createConsoleLogger(minimumLevel: LogLevel = "info"): Logger {
  return {
    log(level, message, fields = {}) {
      if (LEVEL_ORDER[level] < LEVEL_ORDER[minimumLevel]) return;
      const entry = {
        ...fields,
        timestamp: new Date().toISOString(),
        level,
        message,
      };
      const line = `${JSON.stringify(entry)}\n`;
      if (level === "error") process.stderr.write(line);
      else process.stdout.write(line);
    },
  };
}
