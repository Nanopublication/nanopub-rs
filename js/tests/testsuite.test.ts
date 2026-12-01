import {beforeAll, describe, expect, test} from '@jest/globals';
import {NanopubTestSuite, TestSuiteEntry, TestSuiteSubfolder} from '@nanopub/nanopub-testsuite-connector-js';
import {Nanopub} from '../pkg/node';

const TESTSUITE_DOWNLOAD_TIMEOUT_MS = 120_000;

const SUBFOLDERS = [TestSuiteSubfolder.PLAIN, TestSuiteSubfolder.SIGNED, TestSuiteSubfolder.TRUSTY];

/**
 * Return the identifier of a test suite entry.
 *
 * @param entry - The test suite entry.
 * @returns The identifier of the entry, as `<subfolder>/<file>`.
 */
function entryId(entry: TestSuiteEntry): string {
  return `${entry.subfolder}/${entry.name}`;
}

/**
 * Keep only the TriG entries.
 *
 * @param entries - The test suite entries to filter.
 * @returns The TriG entries.
 */
function trigEntries(entries: TestSuiteEntry[]): TestSuiteEntry[] {
  return entries.filter(entry => entry.name.endsWith('.trig'));
}

/**
 * Check whether a test suite entry is parsed and passes the check.
 *
 * @param entry - The test suite entry.
 * @returns `true` if the nanopub is accepted, `false` if parsing or checking fails.
 */
function isAcceptedByCheck(entry: TestSuiteEntry): boolean {
  try {
    new Nanopub(entry.readText()).check();
    return true;
  } catch {
    return false;
  }
}

describe('Nanopublication test suite', () => {
  let testsuite: NanopubTestSuite;

  beforeAll(async () => {
    testsuite = await NanopubTestSuite.getLatest();
  }, TESTSUITE_DOWNLOAD_TIMEOUT_MS);

  test.each(SUBFOLDERS)('valid %s nanopubs pass check', subfolder => {
    const rejected = trigEntries(testsuite.getValid(subfolder))
      .filter(entry => !isAcceptedByCheck(entry))
      .map(entryId);
    expect(rejected).toEqual([]);
  });

  test.each(SUBFOLDERS)('invalid %s nanopubs fail check', subfolder => {
    const accepted = trigEntries(testsuite.getInvalid(subfolder)).filter(isAcceptedByCheck).map(entryId);
    expect(accepted).toEqual([]);
  });
});
