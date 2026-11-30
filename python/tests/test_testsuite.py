"""Check the Python bindings against the shared Nanopublication test suite."""

from pathlib import Path

import pytest
from nanopub_sign import Nanopub
from nanopub_testsuite_connector import NanopubTestSuite, TestSuiteEntry

TESTSUITE_COMMIT_FILE = Path(__file__).resolve().parents[2] / "lib" / "tests" / "resources" / "testsuite.commit"

INVALID_NANOPUBS_ACCEPTED_BY_CHECK = {
    "plain/assertion_graph_uri_not_matching.trig",
    "plain/graphs_uris_equal.trig",
    "plain/illtyped_datatypes_in_assertion.trig",
    "plain/provenance_graph_uri_not_matching.trig",
    "plain/pubinfo_graph_uri_not_matching.trig",
    "trusty/trusty2.trig",
}

UNSUPPORTED_SIGNATURE_ALGORITHMS = {"signed/simple1-signed-dsa.1024.trig"}


def entry_id(entry: TestSuiteEntry) -> str:
    """Return the identifier of a test suite entry.

    Args:
        entry: The test suite entry.

    Returns:
        The identifier of the entry, as ``<subfolder>/<file>``.
    """
    return f"{entry.subfolder.value}/{entry.name}"


def trig_entries(entries: list[TestSuiteEntry]) -> list[TestSuiteEntry]:
    """Keep only the TriG entries, sorted by identifier.

    Args:
        entries: The test suite entries to filter.

    Returns:
        The TriG entries.
    """
    return sorted((entry for entry in entries if entry.name.endswith(".trig")), key=entry_id)


def read_nanopub(entry: TestSuiteEntry) -> str:
    """Read a test suite entry as-is, since newline translation would alter signed content containing carriage returns.

    Args:
        entry: The test suite entry.

    Returns:
        The exact content of the entry.
    """
    return entry.read_bytes().decode("utf-8")


def is_accepted_by_check(entry: TestSuiteEntry) -> bool:
    """Check whether a test suite entry is parsed and passes the check.

    Args:
        entry: The test suite entry.

    Returns:
        ``True`` if the nanopub is accepted, ``False`` if parsing or checking fails.
    """
    try:
        Nanopub(read_nanopub(entry)).check()
    except Exception:
        return False
    return True


def as_param(entry: TestSuiteEntry, expected_failures: set[str], reason: str) -> pytest.param:
    """Wrap a test suite entry as a pytest parameter, marking known failures as strict expected failures.

    Args:
        entry: The test suite entry.
        expected_failures: Identifiers of the entries known to fail.
        reason: Why the known failures fail.

    Returns:
        The pytest parameter for the entry.
    """
    marks = pytest.mark.xfail(strict=True, reason=reason) if entry_id(entry) in expected_failures else ()
    return pytest.param(entry, id=entry_id(entry), marks=marks)


testsuite = NanopubTestSuite.get_at_commit(TESTSUITE_COMMIT_FILE.read_text().strip())


@pytest.mark.parametrize(
    "entry",
    [
        as_param(entry, UNSUPPORTED_SIGNATURE_ALGORITHMS, "Signature algorithm not supported")
        for entry in trig_entries(testsuite.get_valid())
    ],
)
def test_valid_nanopub_passes_check(entry: TestSuiteEntry) -> None:
    """Check that a valid nanopub of the test suite passes the check.

    Args:
        entry: The valid test suite entry.
    """
    Nanopub(read_nanopub(entry)).check()


@pytest.mark.parametrize(
    "entry",
    [
        as_param(entry, INVALID_NANOPUBS_ACCEPTED_BY_CHECK, "Invalid nanopub not rejected yet")
        for entry in trig_entries(testsuite.get_invalid())
    ],
)
def test_invalid_nanopub_fails_check(entry: TestSuiteEntry) -> None:
    """Check that an invalid nanopub of the test suite is rejected when parsed or checked.

    Args:
        entry: The invalid test suite entry.
    """
    assert not is_accepted_by_check(entry)
