export type EnvKind = "text" | "secret" | "id" | "number" | "toggle" | "choice";

/** One setting of a bot; everything but name and value comes from its bot.toml. */
export interface EnvVar {
  name: string;
  value: string;
  secret: boolean;
  description?: string;
  label?: string;
  type: EnvKind;
  required: boolean;
  default?: string;
  group?: string;
  min?: number;
  max?: number;
  unit?: string;
  options?: string[];
  /** Listed in bot.toml, as opposed to added by hand. */
  declared: boolean;
  /** Appeared after the bot was added; cleared by the next save. */
  is_new: boolean;
}

export interface BotSpec {
  id: string;
  name: string;
  exe: string;
  args: string[];
  cwd?: string;
  env: EnvVar[];
  autostart: boolean;
}

export type BotState =
  | { kind: "stopped" }
  | { kind: "starting" }
  | { kind: "running"; pid: number; since_ms: number }
  | { kind: "backoff"; until_ms: number; attempt: number }
  | { kind: "stopping" };

export interface StateEvent {
  id: string;
  state: BotState;
  restarts: number;
  /** Why the last run failed or could not start. */
  last_error: string | null;
  /** The running process still uses the settings from before an edit. */
  needs_restart: boolean;
  /** How many settings still have to be filled in or corrected. */
  problems: number;
}

export type LogStream = "stdout" | "stderr" | "system";

export interface LogLine {
  ts: string;
  stream: LogStream;
  line: string;
}

export interface LogEvent extends LogLine {
  id: string;
}

/** A stretch of the last 24 hours: running, or (`up` false) waiting to restart. */
export interface Span {
  from: number;
  to: number;
  up: boolean;
}
