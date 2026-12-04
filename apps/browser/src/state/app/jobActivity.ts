const JOB_ACTIVITIES = ["sync", "sessionSave", "memoryTrim", "omniboxSuggest", "liveFolders", "historyApply", "import", "siteDataCarry"] as const;
type JobActivity = (typeof JOB_ACTIVITIES)[number];

const HOLDS_MAIN_THREAD: ReadonlySet<JobActivity> = new Set<JobActivity>(["sync", "import", "siteDataCarry"]);
const holdsMainThread = (activity: JobActivity) => HOLDS_MAIN_THREAD.has(activity);

type Span = { activity: JobActivity; start: number; end: number | null };

const KEPT = 32;
const spans: Span[] = [];

export function beginActivity(activity: JobActivity, start = Date.now()): () => void {
  const span: Span = { activity, start, end: null };
  spans.push(span);
  if (spans.length > KEPT) spans.shift();
  return () => {
    if (span.end === null) span.end = Date.now();
  };
}

export function during<T>(activity: JobActivity, run: () => T): T {
  const end = beginActivity(activity);
  let result: T;
  try {
    result = run();
  } catch (error) {
    end();
    throw error;
  }
  if (result instanceof Promise) void result.then(end, end);
  else end();
  return result;
}

