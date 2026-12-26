#!/usr/bin/env -S node --no-warnings=ExperimentalWarning --experimental-strip-types
import { type ChildProcess, spawn, spawnSync } from 'node:child_process';
import { existsSync, readFileSync, rmSync } from 'node:fs';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const USAGE = `Mutation tests of src/ against the vitest suite and the Rust unit tests.

  yarn mutate run  [filters]   check the mutants, and write the results to target/mutants/results.json
  yarn mutate list [filters]   only print the names of the mutants

Filters, combined with "and":
  --file <glob>      source files, such as src/diff.rs
  --re <regex>       names of mutants, as "list" prints them
  --in-diff <file>   only mutants in lines that this output of "git diff --default-prefix" changes
  --rerun <file>     what an earlier results.json did not see caught`;

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const WORK_DIR = path.join(ROOT, 'target', 'mutants');
/** Copy of the crate that the mutants are applied to, so that the working tree never changes. */
const TREE = path.join(WORK_DIR, 'tree');
const TARGET_DIR = path.join(WORK_DIR, 'build');
const ADDON = path.join(WORK_DIR, 'es-git.node');
const LOCK = path.join(WORK_DIR, 'lock');
const RESULTS = path.join(WORK_DIR, 'results.json');
const CRATE_FILES = ['Cargo.toml', 'Cargo.lock', 'build.rs', 'rust-toolchain.toml', '.cargo', 'src'];

const BUILD_ENV = {
  CARGO_TARGET_DIR: TARGET_DIR,
  CARGO_TERM_COLOR: 'never',
  CARGO_INCREMENTAL: '1',
  CARGO_PROFILE_DEV_DEBUG: '0',
  // Without debug information cargo strips the library, and some versions of macOS refuse to load the result.
  CARGO_PROFILE_DEV_STRIP: 'none',
  // The published addon has neither check, so a mutant that only they notice is not caught.
  CARGO_PROFILE_DEV_OVERFLOW_CHECKS: 'false',
  CARGO_PROFILE_DEV_DEBUG_ASSERTIONS: 'false',
};
// Without dyn-symbols, the test executable may need Node's symbols to link.
const RUST_TEST = ['test', '--lib', '--features', 'napi/dyn-symbols'];

const BUILD_TIMEOUT_MS = 30 * 60_000;
const RUST_TEST_TIMEOUT_MS = 2 * 60_000;
const TIMEOUT_FACTOR = 4;
const TIMEOUT_MARGIN_MS = 20_000;
const MAX_FLAKES = 3;
/** Specs that call a function by name run first only if they are few. More than that is most of the suite. */
const MAX_CALLERS = 3;
/** Clones from github.com, so that an outage would look like a caught mutant. */
const NETWORK_TEST = 'clone from a remote with a publicly trusted certificate';
const INFRASTRUCTURE_FAILURE =
  /\b(ENOSPC|EMFILE|ENFILE|ENOMEM|EAGAIN|SIGKILL)\b|No space left on device|Too many open files|Cannot allocate memory|Resource temporarily unavailable/;

interface Mutant {
  name: string;
  file: string;
  function: { function_name: string; span: { start: { line: number } } } | null;
  diff: string;
}

/**
 * - `caught`: the same test failed twice in a row, or crashed the Node process twice in a row.
 * - `timeout`: the tests hung twice in a row. Counts as caught.
 * - `unviable`: does not compile.
 * - `flaky`: tests failed, but never the same one twice in a row.
 * - `error`: could not be checked.
 * - `unchecked`: the run stopped before this mutant.
 */
type Status = 'caught' | 'timeout' | 'unviable' | 'survived' | 'flaky' | 'error' | 'unchecked';

interface Result {
  name: string;
  diff: string;
  status: Status;
  /** What decided the status: `first`, `suite` or `rust`. */
  stage?: string;
  detail?: string[];
  /** Failures that did not happen again with the same mutant. */
  flakes?: string[];
  /** Tests that were skipped with this mutant, but not without it. */
  skipped?: string[];
}

interface Results {
  /** Tests that this platform skips. No mutant can be caught by them. */
  skipped: string[];
  /** Whether the unmutated build still passed after the last mutant. */
  healthy: boolean;
  mutants: Result[];
}

interface Finished {
  ok: boolean;
  timedOut: boolean;
  stdout: string;
  stderr: string;
}

let running: ChildProcess | undefined;

function killGroup(child: ChildProcess) {
  if (child.pid == null) {
    return;
  }
  try {
    process.kill(-child.pid, 'SIGKILL');
  } catch (error) {
    // macOS answers EPERM when only zombies are left in the group.
    if (!['ESRCH', 'EPERM'].includes((error as NodeJS.ErrnoException).code ?? '')) {
      throw error;
    }
  }
}

/** Runs a command in a process group of its own and leaves none of its processes behind. */
function run(command: string, args: string[], cwd: string, env: NodeJS.ProcessEnv, timeoutMs: number) {
  return new Promise<Finished>((resolve, reject) => {
    const child = spawn(command, args, {
      cwd,
      env: { ...process.env, ...env },
      detached: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    running = child;
    let stdout = '';
    let stderr = '';
    let timedOut = false;
    child.stdout.setEncoding('utf8').on('data', chunk => {
      stdout += chunk;
    });
    child.stderr.setEncoding('utf8').on('data', chunk => {
      stderr += chunk;
    });
    const timer = setTimeout(() => {
      timedOut = true;
      killGroup(child);
    }, timeoutMs);
    child.on('error', reject);
    child.on('exit', () => killGroup(child));
    child.on('close', code => {
      clearTimeout(timer);
      running = undefined;
      resolve({ ok: code === 0, timedOut, stdout, stderr });
    });
  });
}

function listMutants(filters: { file?: string; re?: string; 'in-diff'?: string; rerun?: string }): Mutant[] {
  const args = ['mutants', '--list', '--json', '--diff'];
  for (const name of ['file', 're', 'in-diff'] as const) {
    const value = filters[name];
    if (value != null) {
      args.push(`--${name}`, value);
    }
  }
  const listed = spawnSync('cargo', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1024 ** 3 });
  if (listed.status !== 0) {
    throw new Error(`cargo mutants failed. Is it installed? (cargo install cargo-mutants --locked)\n${listed.stderr}`);
  }
  const mutants = (JSON.parse(listed.stdout || '[]') as Mutant[]).filter(isCompiledHere);
  return filters.rerun == null
    ? mutants
    : pickMutants(mutants, openMutants(JSON.parse(readFileSync(filters.rerun, 'utf8')) as Results));
}

/** cargo-mutants also mutates functions for other platforms, which would always survive. */
function isCompiledHere(mutant: Mutant): boolean {
  if (mutant.function == null) {
    return true;
  }
  const lines = readFileSync(path.join(ROOT, mutant.file), 'utf8').split('\n');
  const item = lines.slice(mutant.function.span.start.line - 1);
  const attributes = item.slice(
    0,
    item.findIndex(line => !line.startsWith('#['))
  );
  return !attributes.some(attribute => ['#[cfg(windows)]', '#[cfg(not(unix))]'].includes(attribute.trim()));
}

/** Without a passing check at the end, the environment may have failed the tests, not the mutants. */
export function openMutants({ healthy, mutants }: Results): Result[] {
  const settled: Status[] = healthy ? ['unviable', 'caught', 'timeout'] : ['unviable'];
  return mutants.filter(mutant => !settled.includes(mutant.status));
}

type Named = Pick<Mutant, 'name' | 'diff'>;

/** Finds mutants of an earlier run. When the source has changed since, the position in the name is ignored. */
export function pickMutants<T extends Named>(mutants: T[], wanted: Named[]): T[] {
  const withoutPosition = (name: string) => name.replace(/^([^:]+):\d+:\d+: /, '$1: ');
  const picked = new Set<T>();
  for (const { name, diff } of wanted) {
    const same = mutants.filter(mutant => mutant.name === name && mutant.diff === diff);
    const found =
      same.length > 0 ? same : mutants.filter(mutant => withoutPosition(mutant.name) === withoutPosition(name));
    if (found.length === 0) {
      console.warn(`No such mutant anymore: ${name}`);
    }
    for (const mutant of found) {
      picked.add(mutant);
    }
  }
  return mutants.filter(mutant => picked.has(mutant));
}

interface TestRun {
  outcome: 'passed' | 'failed' | 'timeout' | 'error';
  /** What failed, with the same words each time. */
  failures: string[];
  /** Specs to repeat. Empty if only a run of all of them can repeat the failure. */
  specs: string[];
  skipped: string[];
  /** Output that explains the failures. */
  detail: string[];
}

const PASSED: TestRun = { outcome: 'passed', failures: [], specs: [], skipped: [], detail: [] };
const HUNG: TestRun = { ...PASSED, outcome: 'timeout', failures: ['the tests hung'] };

interface VitestReport {
  testResults: {
    name: string;
    status: string;
    message: string;
    startTime: number;
    endTime: number;
    assertionResults: { fullName: string; status: string; failureMessages: string[] | null }[];
  }[];
}

const lastLines = (text: string) => text.trimEnd().split('\n').slice(-15);

async function runVitest(specs: string[], bail: boolean, timeoutMs: number): Promise<[TestRun, VitestReport | null]> {
  // Killed tests leave their files behind. This must be outside of the repository, which libgit2 would discover.
  const tmp = await fs.mkdtemp(path.join(await fs.realpath(os.tmpdir()), 'es-git-mutate-'));
  const reportFile = path.join(tmp, 'vitest-report.json');
  try {
    const args = [path.join(ROOT, 'node_modules/vitest/vitest.mjs'), 'run', '--reporter=default', '--reporter=json'];
    args.push(`--root=${ROOT}`, `--config=${path.join(ROOT, '.scripts/mutate.vitest.mts')}`);
    args.push(`--testNamePattern=^(?!.*${NETWORK_TEST})`);
    args.push(`--outputFile.json=${reportFile}`, ...(bail ? ['--bail=1'] : []), ...specs);
    // The git configuration of the user changes the results of some tests.
    const home = { HOME: tmp, XDG_CONFIG_HOME: tmp };
    const env = { ...home, ES_GIT_MUTATE_ADDON: ADDON, TMPDIR: tmp, NO_COLOR: '1' };
    // A mutant can make tests write to a relative path, so they must not run in the repository.
    const { ok, timedOut, stdout, stderr } = await run(process.execPath, args, tmp, env, timeoutMs);
    const output = `${stdout}\n${stderr}`;
    if (timedOut) {
      return [HUNG, null];
    }
    if (!existsSync(reportFile)) {
      return [{ ...PASSED, outcome: 'error', detail: lastLines(output) }, null];
    }
    const report = JSON.parse(await fs.readFile(reportFile, 'utf8')) as VitestReport;
    return [ok ? { ...PASSED, skipped: skippedTests(report) } : readFailure(report, output), report];
  } finally {
    await fs.rm(tmp, { recursive: true, force: true, maxRetries: 3 });
  }
}

const specPath = (spec: { name: string }) => path.relative(ROOT, spec.name);

function skippedTests(report: VitestReport): string[] {
  return report.testResults.flatMap(spec =>
    spec.assertionResults
      .filter(test => test.status !== 'passed')
      .map(test => `${specPath(spec)} > ${test.fullName.trim()}`)
  );
}

function readFailure(report: VitestReport, output: string): TestRun {
  let specs = report.testResults.filter(spec => spec.status === 'failed');
  let failures = specs.flatMap(spec => {
    const names = spec.assertionResults.filter(test => test.status === 'failed').map(test => test.fullName.trim());
    return names.length > 0
      ? names.map(name => `${specPath(spec)} > ${name}`)
      : [`${specPath(spec)} failed outside of its tests`];
  });
  let detail = specs.map(spec => spec.message.split('\n')[0] ?? '').filter(message => message !== '');
  if (specs.length === 0 && output.includes('Unhandled Error')) {
    // The report leaves out errors outside of tests. A spec whose process crashed has passed, with pending tests.
    specs = report.testResults.filter(spec => spec.assertionResults.some(test => test.status === 'pending'));
    detail = [...output.matchAll(/^(?:Caused by: )?(\w*Error: .+)$/gm)].map(match => match[1] ?? '');
    failures = specs.length > 0 ? specs.map(spec => `${specPath(spec)} did not finish`) : detail;
  }
  const isBroken = failures.length === 0 || INFRASTRUCTURE_FAILURE.test(output);
  return {
    ...PASSED,
    outcome: isBroken ? 'error' : 'failed',
    failures,
    specs: specs.map(specPath),
    detail: isBroken ? lastLines(output) : detail,
  };
}

async function runRustTests(): Promise<TestRun> {
  const built = await run('cargo', [...RUST_TEST, '--no-run'], TREE, BUILD_ENV, BUILD_TIMEOUT_MS);
  if (!built.ok) {
    return { ...PASSED, outcome: 'error', detail: lastLines(built.stderr) };
  }
  const { ok, timedOut, stdout, stderr } = await run('cargo', RUST_TEST, TREE, BUILD_ENV, RUST_TEST_TIMEOUT_MS);
  if (timedOut) {
    return HUNG;
  }
  return ok ? PASSED : readRustFailure(`${stdout}\n${stderr}`);
}

export function readRustFailure(output: string): TestRun {
  const failures = [...output.matchAll(/^test (\S+) \.\.\. FAILED$/gm)].map(match => `cargo test ${match[1]}`);
  const crash = /\(signal: \d+, \w+/.exec(output);
  if (crash != null) {
    failures.push(`cargo test crashed ${crash[0]})`);
  }
  const isBroken = failures.length === 0 || INFRASTRUCTURE_FAILURE.test(output);
  return { ...PASSED, outcome: isBroken ? 'error' : 'failed', failures, detail: isBroken ? lastLines(output) : [] };
}

/**
 * Runs `test` until it passes, or the same thing fails twice in a row. `again` gets the first failure and repeats only
 * what is needed to confirm it.
 */
export async function confirmFailure(
  test: () => Promise<TestRun>,
  again: (failure: TestRun) => Promise<TestRun>,
  flakes: string[]
): Promise<TestRun | 'flaky'> {
  while (flakes.length < MAX_FLAKES) {
    const first = await test();
    if (first.outcome === 'passed' || first.outcome === 'error') {
      return first;
    }
    const second = await again(first);
    if (second.outcome === 'error') {
      return second;
    }
    const failures = first.failures.filter(failure => second.failures.includes(failure));
    if (failures.length > 0) {
      return { ...second, failures };
    }
    flakes.push(first.failures.join(', '));
  }
  return 'flaky';
}

/** Chooses the specs that are likely to catch mutants. */
class Specs {
  readonly all: string[];
  readonly #texts = new Map<string, string>();
  readonly #durations = new Map<string, number>();
  readonly #lastCatch = new Map<string, string>();
  /** Tests that this platform skips. */
  skipped: string[] = [];

  constructor(files: string[]) {
    this.all = files;
    for (const file of files) {
      this.#texts.set(file, readFileSync(path.join(ROOT, file), 'utf8'));
    }
  }

  static async find() {
    const files = await fs.readdir(path.join(ROOT, 'tests'));
    return new Specs(
      files
        .filter(file => file.endsWith('.spec.ts'))
        .sort()
        .map(file => `tests/${file}`)
    );
  }

  learnBaseline(report: VitestReport) {
    this.skipped = skippedTests(report);
    for (const spec of report.testResults) {
      this.#durations.set(specPath(spec), spec.endTime - spec.startTime);
    }
  }

  timeoutFor(specs: string[]) {
    const expected = specs.reduce((sum, spec) => sum + (this.#durations.get(spec) ?? 0), 0);
    return TIMEOUT_MARGIN_MS + TIMEOUT_FACTOR * expected;
  }

  learnCatch(mutant: Mutant, spec: string | undefined) {
    if (spec != null) {
      this.#lastCatch.set(mutant.file, spec);
    }
  }

  /** The spec named like the source file, those that call the function, and the one that last caught a neighbor. */
  likelyFor(mutant: Mutant): string[] {
    const likely = new Set<string>();
    const sameName = `tests/${path.basename(mutant.file, '.rs').replaceAll('_', '-')}.spec.ts`;
    if (this.#texts.has(sameName)) {
      likely.add(sameName);
    }
    const lastCatch = this.#lastCatch.get(mutant.file);
    if (lastCatch != null) {
      likely.add(lastCatch);
    }
    const rustName = mutant.function?.function_name ?? '';
    if (rustName !== '' && !rustName.startsWith('<')) {
      const jsName = (rustName.split('::').pop() ?? '').replace(/_([a-z0-9])/g, (_, letter) => letter.toUpperCase());
      const call = new RegExp(`\\b${jsName}\\(`);
      const callers = this.all.filter(spec => call.test(this.#texts.get(spec) ?? ''));
      if (callers.length <= MAX_CALLERS) {
        for (const spec of callers) {
          likely.add(spec);
        }
      }
    }
    return [...likely];
  }
}

async function buildAddon(): Promise<Finished> {
  const args = ['build', '--message-format=json-render-diagnostics'];
  const built = await run('cargo', args, TREE, BUILD_ENV, BUILD_TIMEOUT_MS);
  // macOS kills processes that load a signed library whose file was overwritten in place.
  await fs.rm(ADDON, { force: true });
  if (built.ok) {
    await fs.copyFile(builtLibrary(built.stdout), ADDON);
  }
  return built;
}

/** Where cargo put the library depends on its configuration, such as `build.target`. */
function builtLibrary(messages: string): string {
  const libraries = messages
    .split('\n')
    .filter(line => line.startsWith('{'))
    .map(line => JSON.parse(line) as { reason: string; target?: { crate_types: string[] }; filenames?: string[] })
    .filter(message => message.reason === 'compiler-artifact' && message.target?.crate_types.includes('cdylib'))
    .flatMap(message => message.filenames ?? [])
    .filter(file => /\.(so|dylib)$/.test(file));
  const [library] = libraries;
  if (library == null || libraries.length > 1) {
    throw new Error(`Expected one library from cargo build, but got: ${libraries.join(', ') || 'none'}`);
  }
  return library;
}

type Verdict = Omit<Result, 'name' | 'diff'>;

async function testMutant(mutant: Mutant, specs: Specs): Promise<Verdict> {
  const built = await buildAddon();
  if (!built.ok) {
    const isRejected =
      built.stderr.includes('could not compile') &&
      !/linking with|No space left|quota exceeded|\(signal: /.test(built.stderr);
    return { status: isRejected && !built.timedOut ? 'unviable' : 'error', detail: lastLines(built.stderr) };
  }

  const flakes: string[] = [];
  const skipped: string[] = [];
  const likely = specs.likelyFor(mutant);
  const others = specs.all.filter(spec => !likely.includes(spec));
  const vitest = async (files: string[]) => (await runVitest(files, true, specs.timeoutFor(files)))[0];
  const vitestStage = (files: string[]) =>
    confirmFailure(
      () => vitest(files),
      failure => vitest(failure.specs.length > 0 ? failure.specs : files),
      flakes
    );
  const stages: [string, () => Promise<TestRun | 'flaky'>][] = [
    ['first', () => vitestStage(likely)],
    ['suite', () => vitestStage(others)],
    ['rust', () => confirmFailure(runRustTests, runRustTests, flakes)],
  ];
  for (const [stage, check] of stages.slice(likely.length > 0 ? 0 : 1)) {
    const result = await check();
    if (result === 'flaky') {
      return { status: 'flaky', stage, flakes, skipped };
    }
    skipped.push(...result.skipped.filter(test => !specs.skipped.includes(test)));
    if (result.outcome !== 'passed') {
      specs.learnCatch(mutant, result.specs[0]);
      const status = result.outcome === 'failed' ? 'caught' : result.outcome;
      return { status, stage, detail: [...result.failures, ...result.detail], flakes, skipped };
    }
  }
  return { status: 'survived', flakes, skipped };
}

async function checkUnmutated(specs: Specs, timeoutMs: number): Promise<VitestReport> {
  const built = await buildAddon();
  if (!built.ok) {
    throw new Error(`The unmutated code does not build:\n${built.stderr}`);
  }
  let report: VitestReport | null = null;
  const all = async () => {
    const [result, latest] = await runVitest(specs.all, false, timeoutMs);
    report = latest;
    return result;
  };
  const again = async ({ specs: failed }: TestRun) =>
    (await runVitest(failed.length > 0 ? failed : specs.all, false, timeoutMs))[0];
  const flakes: string[] = [];
  const results = [await confirmFailure(all, again, flakes), await confirmFailure(runRustTests, runRustTests, flakes)];
  for (const flake of flakes) {
    console.warn(`Flaky without any mutant: ${flake}`);
  }
  for (const result of results) {
    if (result === 'flaky' || result.outcome !== 'passed') {
      const reason = result === 'flaky' ? flakes : [...result.failures, ...result.detail];
      throw new Error(`The tests fail without any mutant:\n${reason.join('\n')}`);
    }
  }
  if (report == null) {
    throw new Error('vitest wrote no report');
  }
  return report;
}

async function runMutants(mutants: Mutant[]) {
  const results: Results = {
    skipped: [],
    healthy: false,
    mutants: mutants.map(({ name, diff }) => ({ name, diff, status: 'unchecked' })),
  };
  // Replaces the file at once, so that an interrupted run leaves valid JSON behind.
  const save = async () => {
    await fs.writeFile(`${RESULTS}.tmp`, `${JSON.stringify(results, null, 2)}\n`);
    await fs.rename(`${RESULTS}.tmp`, RESULTS);
  };
  await save();

  await fs.rm(TREE, { recursive: true, force: true });
  await fs.mkdir(TREE, { recursive: true });
  for (const file of CRATE_FILES) {
    await fs.cp(path.join(ROOT, file), path.join(TREE, file), { recursive: true });
  }

  console.info(`Checking the unmutated build, then ${mutants.length} mutants`);
  const specs = await Specs.find();
  specs.learnBaseline(await checkUnmutated(specs, BUILD_TIMEOUT_MS));
  results.skipped = specs.skipped;

  for (const [index, mutant] of mutants.entries()) {
    const start = Date.now();
    const file = path.join(TREE, mutant.file);
    const original = await fs.readFile(file);
    const patched = spawnSync('patch', ['-s', '-F0', file], { input: mutant.diff, encoding: 'utf8' });
    if (patched.status !== 0) {
      throw new Error(`Cannot apply ${mutant.name}. Did src change during the run?\n${patched.stdout}`);
    }
    const verdict = await testMutant(mutant, specs);
    await fs.writeFile(file, original);

    const seconds = Math.round((Date.now() - start) / 1000);
    results.mutants[index] = { name: mutant.name, diff: mutant.diff, ...verdict };
    await save();
    const stage = verdict.stage == null ? '' : ` (${verdict.stage})`;
    console.info(`[${index + 1}/${mutants.length}] ${verdict.status}${stage} ${seconds}s ${mutant.name}`);
  }

  // Whatever broke the environment on the way would have "caught" the mutants after it.
  try {
    await checkUnmutated(specs, specs.timeoutFor(specs.all));
    results.healthy = true;
  } catch (error) {
    console.error('The environment broke during the run, so no catch counts. Check everything again with --rerun.');
    console.error(error);
    process.exitCode = 1;
    results.mutants = results.mutants.map(mutant =>
      ['caught', 'timeout'].includes(mutant.status) ? { ...mutant, status: 'unchecked' } : mutant
    );
  }
  await save();
  console.info(renderReport(results));
}

async function acquireLock() {
  await fs.mkdir(WORK_DIR, { recursive: true });
  if (existsSync(LOCK)) {
    const pid = Number(await fs.readFile(LOCK, 'utf8'));
    if (spawnSync('kill', ['-0', String(pid)]).status === 0) {
      throw new Error(`Another run (process ${pid}) uses ${WORK_DIR}`);
    }
    await fs.rm(LOCK);
  }
  await fs.writeFile(LOCK, String(process.pid), { flag: 'wx' });
  process.on('exit', () => rmSync(LOCK, { force: true }));
  for (const signal of ['SIGINT', 'SIGTERM'] as const) {
    process.on(signal, () => {
      if (running != null) {
        killGroup(running);
      }
      process.exit(1);
    });
  }
}

function renderReport({ mutants, skipped }: Results): string {
  const withStatus = (status: Status) => mutants.filter(mutant => mutant.status === status);
  const out: string[] = [];
  for (const mutant of [...withStatus('survived'), ...withStatus('flaky'), ...withStatus('error')]) {
    out.push('', `${mutant.status.toUpperCase()} ${mutant.name}`, mutant.diff.trimEnd());
    if (mutant.status === 'error') {
      out.push(...(mutant.detail ?? []));
    }
    out.push(...(mutant.flakes ?? []).map(flake => `Failed once, but not again: ${flake}`));
    out.push(...(mutant.skipped ?? []).map(test => `Skipped, although it runs without a mutant: ${test}`));
  }
  if (skipped.length > 0) {
    out.push('', 'Tests that did not run, with or without mutants:', ...skipped.map(test => `- ${test}`));
  }
  const counts = (['survived', 'flaky', 'error', 'unchecked', 'timeout', 'caught', 'unviable'] as const).map(
    status => `${withStatus(status).length} ${status}`
  );
  out.push('', `${mutants.length} mutants: ${counts.join(', ')}. Written to ${RESULTS}`);
  return out.join('\n');
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      file: { type: 'string' },
      re: { type: 'string' },
      'in-diff': { type: 'string' },
      rerun: { type: 'string' },
      help: { type: 'boolean', default: false },
    },
  });
  const command = values.help ? undefined : positionals[0];
  if (command === 'list') {
    console.info(
      listMutants(values)
        .map(mutant => mutant.name)
        .join('\n')
    );
  } else if (command === 'run') {
    const mutants = listMutants(values);
    await acquireLock();
    await runMutants(mutants);
  } else {
    console.info(USAGE);
    process.exitCode = values.help ? 0 : 2;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await main();
}
