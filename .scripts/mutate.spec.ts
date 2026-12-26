import { describe, expect, it } from 'vitest';
import { confirmFailure, mergeResults, pickMutants, readRustFailure } from './mutate';

describe('pickMutants', () => {
  const mutants = [
    { name: 'src/a.rs:3:5: replace + with - in add', diff: 'first' },
    { name: 'src/a.rs:9:5: replace + with - in add', diff: 'second' },
    { name: 'src/b.rs:3:5: replace + with - in add', diff: 'other file' },
  ];

  it.each([
    {
      title: 'takes only the mutant at the given position',
      wanted: { name: 'src/a.rs:9:5: replace + with - in add' },
      found: [1],
    },
    {
      title: 'takes only the mutant at the given position with the same diff',
      wanted: { name: 'src/a.rs:9:5: replace + with - in add', diff: 'second' },
      found: [1],
    },
    {
      title: 'does not trust a position that another mutant has taken',
      wanted: { name: 'src/a.rs:3:5: replace + with - in add', diff: 'second' },
      found: [0, 1],
    },
    {
      title: 'finds mutants that moved',
      wanted: { name: 'src/a.rs:7:5: replace + with - in add', diff: 'first' },
      found: [0, 1],
    },
    {
      title: 'ignores mutants that are gone',
      wanted: { name: 'src/a.rs:3:5: replace * with / in add' },
      found: [],
    },
  ])('$title', ({ wanted, found }) => {
    expect(pickMutants(mutants, [wanted])).toEqual(found.map(index => mutants[index]));
  });
});

describe('confirmFailure', () => {
  const run = (outcome: 'passed' | 'failed' | 'timeout', ...failures: string[]) => ({
    outcome,
    failures,
    specs: [],
    skipped: [],
    detail: [],
  });
  const passed = run('passed');
  const hung = run('timeout', 'the tests hung');

  it.each([
    {
      title: 'reports only what failed twice in a row',
      runs: [run('failed', 'a', 'b'), run('failed', 'b', 'c')],
      expected: run('failed', 'b'),
      flakes: [],
    },
    { title: 'reports tests that hang twice in a row', runs: [hung, hung], expected: hung, flakes: [] },
    {
      title: 'goes on after a failure that does not repeat',
      runs: [run('failed', 'a'), passed, passed],
      expected: passed,
      flakes: ['a'],
    },
    { title: 'goes on after hanging once', runs: [hung, passed, passed], expected: passed, flakes: ['the tests hung'] },
    {
      title: 'gives up when each repetition fails in another way',
      runs: [run('failed', 'a'), run('failed', 'b'), hung, run('failed', 'a'), run('failed', 'c'), hung],
      expected: 'flaky',
      flakes: ['a', 'the tests hung', 'c'],
    },
  ])('$title', async ({ runs, expected, flakes }) => {
    const queue = [...runs];
    const next = async () => queue.shift()!;
    const seen: string[] = [];
    expect(await confirmFailure(next, next, seen)).toEqual(expected);
    expect(seen).toEqual(flakes);
    expect(queue).toEqual([]);
  });
});

describe('readRustFailure', () => {
  it.each([
    {
      title: 'a failed test',
      output: 'test pull::tests::a ... FAILED\ntest pull::tests::b ... ok\n',
      outcome: 'failed',
      failures: ['cargo test pull::tests::a'],
    },
    {
      title: 'a crash',
      output:
        "error: test failed\n  process didn't exit successfully: `es_git` (signal: 6, SIGABRT: process abort signal)",
      outcome: 'failed',
      failures: ['cargo test crashed (signal: 6, SIGABRT)'],
    },
    {
      title: 'a full disk',
      output: 'test pull::tests::a ... FAILED\nos error 28: No space left on device',
      outcome: 'error',
      failures: ['cargo test pull::tests::a'],
    },
    { title: 'a run that ended for another reason', output: 'error: no such command', outcome: 'error', failures: [] },
  ])('reads $title', ({ output, outcome, failures }) => {
    expect(readRustFailure(output)).toMatchObject({ outcome, failures });
  });
});

describe('mergeResults', () => {
  const mutant = (name: string) => ({
    name,
    file: 'src/a.rs',
    function: null,
    span: { start: { line: 1, column: 1 } },
    diff: '',
  });
  const result = (name: string, status: 'caught' | 'survived' | 'unviable') => ({
    name,
    file: 'src/a.rs',
    line: 1,
    function: null,
    diff: '',
    status,
    seconds: 1,
  });
  const shard = (healthy: boolean, ...mutants: ReturnType<typeof result>[]) => ({
    shard: '0/2',
    skipped: [],
    baselineSeconds: 1,
    healthy,
    mutants,
  });
  const statuses = (merged: ReturnType<typeof mergeResults>) =>
    merged.mutants.map(({ name, status }) => [name, status]);

  it('is healthy when every mutant was checked', () => {
    const merged = mergeResults(
      [shard(true, result('a', 'caught')), shard(true, result('b', 'survived'))],
      [mutant('a'), mutant('b')]
    );
    expect(merged.healthy).toBe(true);
    expect(statuses(merged)).toEqual([
      ['a', 'caught'],
      ['b', 'survived'],
    ]);
  });

  it('keeps the mutants of a missing shard as unchecked', () => {
    const merged = mergeResults([shard(true, result('a', 'caught'))], [mutant('a'), mutant('b')]);
    expect(merged.healthy).toBe(false);
    expect(statuses(merged)).toEqual([
      ['a', 'caught'],
      ['b', 'unchecked'],
    ]);
  });

  it('does not count the catches of a shard that ended with a broken environment', () => {
    const merged = mergeResults(
      [shard(false, result('a', 'caught'), result('b', 'survived'), result('c', 'unviable'))],
      []
    );
    expect(merged.healthy).toBe(false);
    expect(statuses(merged)).toEqual([
      ['a', 'unchecked'],
      ['b', 'survived'],
      ['c', 'unviable'],
    ]);
  });
});
