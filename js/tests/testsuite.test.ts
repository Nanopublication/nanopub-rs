import {beforeAll, describe, expect, test} from '@jest/globals';
import {readFileSync} from 'fs';
import {resolve} from 'path';
import {NanopubTestSuite, TestSuiteEntry, TestSuiteSubfolder} from '@nanopub/nanopub-testsuite-connector-js';
import {Nanopub} from '../pkg/node';

const TESTSUITE_COMMIT = readFileSync(resolve(__dirname, '../../lib/tests/resources/testsuite.commit'), 'utf8').trim();

const TESTSUITE_DOWNLOAD_TIMEOUT_MS = 120_000;

const INVALID_NANOPUBS_ACCEPTED_BY_CHECK = [
  'plain/assertion_graph_uri_not_matching.trig',
  'plain/graphs_uris_equal.trig',
  'plain/illtyped_datatypes_in_assertion.trig',
  'plain/provenance_graph_uri_not_matching.trig',
  'plain/pubinfo_graph_uri_not_matching.trig',
  'trusty/trusty2.trig'
];

const UNSUPPORTED_SIGNATURE_ALGORITHMS = ['signed/simple1-signed-dsa.1024.trig'];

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

/**
 * Return the known entries of a subfolder from a list of identifiers.
 *
 * @param ids - Identifiers of test suite entries, as `<subfolder>/<file>`.
 * @param subfolder - The subfolder to keep.
 * @returns The sorted identifiers belonging to the subfolder.
 */
function idsInSubfolder(ids: string[], subfolder: TestSuiteSubfolder): string[] {
  return ids.filter(id => id.startsWith(`${subfolder}/`)).sort();
}

describe('Nanopublication test suite', () => {
  let testsuite: NanopubTestSuite;

  beforeAll(async () => {
    testsuite = await NanopubTestSuite.getAtCommit(TESTSUITE_COMMIT);
  }, TESTSUITE_DOWNLOAD_TIMEOUT_MS);

  test.each(SUBFOLDERS)('valid %s nanopubs pass check', subfolder => {
    const rejected = trigEntries(testsuite.getValid(subfolder))
      .filter(entry => !UNSUPPORTED_SIGNATURE_ALGORITHMS.includes(entryId(entry)))
      .filter(entry => !isAcceptedByCheck(entry))
      .map(entryId);
    expect(rejected).toEqual([]);
  });

  test.each(SUBFOLDERS)('invalid %s nanopubs fail check', subfolder => {
    const accepted = trigEntries(testsuite.getInvalid(subfolder)).filter(isAcceptedByCheck).map(entryId).sort();
    expect(accepted).toEqual(idsInSubfolder(INVALID_NANOPUBS_ACCEPTED_BY_CHECK, subfolder));
  });
});
