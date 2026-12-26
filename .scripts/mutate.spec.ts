import { describe, expect, it } from 'vitest';
import { confirmFailure, openMutants, pickMutants, readRustFailure } from './mutate';

describe('pickMutants', () => {
  const mutants = [
    { name: 'src/a.rs:3:5: replace + with - in add', diff: 'first' },
    { name: 'src/a.rs:9:5: replace + with - in add', diff: 'second' },
    { name: 'src/b.rs:3:5: replace + with - in add', diff: 'other file' },
  ];

  it.each([
    {
      title: 'takes only the same mutant if it did not move',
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
      wanted: { name: 'src/a.rs:3:5: replace * with / in add', diff: 'first' },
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

describe('openMutants', () => {
  const statuses = ['caught', 'timeout', 'unviable', 'survived', 'flaky', 'error', 'unchecked'] as const;
  const mutants = statuses.map(status => ({ name: status, diff: '', status }));
  const open = (healthy: boolean) => openMutants({ healthy, skipped: [], mutants }).map(({ name }) => name);

  it('takes what was not caught', () => {
    expect(open(true)).toEqual(['survived', 'flaky', 'error', 'unchecked']);
  });

  it('does not count catches when the run was interrupted or its environment broke', () => {
    expect(open(false)).toEqual(['caught', 'timeout', 'survived', 'flaky', 'error', 'unchecked']);
  });
});
