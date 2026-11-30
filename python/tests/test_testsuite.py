"""Check the Python bindings against the shared Nanopublication test suite."""

import pytest
from nanopub_sign import Nanopub
from nanopub_testsuite_connector import NanopubTestSuite, TestSuiteEntry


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


testsuite = NanopubTestSuite.get_latest()


@pytest.mark.parametrize("entry", trig_entries(testsuite.get_valid()), ids=entry_id)
def test_valid_nanopub_passes_check(entry: TestSuiteEntry) -> None:
    """Check that a valid nanopub of the test suite passes the check.

    Args:
        entry: The valid test suite entry.
    """
    Nanopub(read_nanopub(entry)).check()


@pytest.mark.parametrize("entry", trig_entries(testsuite.get_invalid()), ids=entry_id)
def test_invalid_nanopub_fails_check(entry: TestSuiteEntry) -> None:
    """Check that an invalid nanopub of the test suite is rejected when parsed or checked.

    Args:
        entry: The invalid test suite entry.
    """
    assert not is_accepted_by_check(entry)
