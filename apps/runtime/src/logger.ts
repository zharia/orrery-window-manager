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

export function createConsoleLogger(minimumLevel: LogLevel = "info"): Logger {
  return {
    log(level, message, fields = {}) {
      if (LEVEL_ORDER[level] < LEVEL_ORDER[minimumLevel]) return;
      const entry = {
        timestamp: new Date().toISOString(),
        level,
        message,
        ...fields,
      };
      const line = `${JSON.stringify(entry)}\n`;
      if (level === "error") process.stderr.write(line);
      else process.stdout.write(line);
    },
  };
}
