"""Lumen from Python: the tests run against the module maturin built."""

from pathlib import Path

import pytest

import lumen

LAB = Path(__file__).resolve().parents[2]
LIBRARY = LAB / "library"


def test_the_version_matches_the_crate():
    assert lumen.__version__ == "0.18.0"


def test_indexes_a_folder_and_finds_the_best_match_first():
    index = lumen.Index.from_paths([LIBRARY])
    assert len(index) == 5
    hits = index.search("fog")
    assert hits, "the library mentions fog"
    scores = [hit.score for hit in hits]
    assert scores == sorted(scores, reverse=True)
    assert all(isinstance(hit.path, str) and hit.title for hit in hits)


def test_top_limits_the_results():
    index = lumen.Index.from_paths([str(LIBRARY)])
    assert len(index.search("the", top=2)) == 2
    assert index.search("the", top=0) == []


def test_documents_added_from_python_are_searchable():
    index = lumen.Index()
    first = index.add("notes/a.txt", "Fog over the harbour")
    second = index.add("notes/b.txt", "Gulls over the quay")
    assert (first, second) == (0, 1)
    assert [hit.path for hit in index.search("harbour OR quay")] == [
        "notes/a.txt",
        "notes/b.txt",
    ]
    assert [hit.id for hit in index.search("over AND NOT fog")] == [1]
    document = index.document(0)
    assert (document.title, document.words) == ("Fog over the harbour", 4)
    assert repr(index) == "Index(2 documents, 6 terms)"


def test_a_bad_query_is_a_value_error():
    index = lumen.Index()
    with pytest.raises(ValueError, match="bad query: a '\\(' is never closed"):
        index.search("(fog")


def test_a_missing_file_is_file_not_found():
    with pytest.raises(FileNotFoundError, match="no-such-file.txt"):
        lumen.Index.from_paths([LAB / "no-such-file.txt"])


def test_an_unknown_id_is_an_index_error():
    with pytest.raises(IndexError, match="no document with id 9"):
        lumen.Index().document(9)


def test_hits_are_read_only():
    index = lumen.Index()
    index.add("a.txt", "fog")
    hit = index.search("fog")[0]
    with pytest.raises(AttributeError):
        hit.score = 100.0


def test_an_index_saved_from_python_loads_again(tmp_path):
    index = lumen.Index.from_paths([LIBRARY])
    saved = tmp_path / "library.lumen"
    index.save(saved)
    again = lumen.Index.load(saved)
    assert len(again) == len(index)
    assert [hit.path for hit in again.search("fog")] == [
        hit.path for hit in index.search("fog")
    ]


def test_a_file_that_is_not_an_index_is_a_lumen_error(tmp_path):
    bogus = tmp_path / "bogus.lumen"
    bogus.write_text("not json", encoding="utf-8")
    with pytest.raises(lumen.LumenError, match="is not a Lumen index"):
        lumen.Index.load(bogus)


def test_the_example_prints_what_the_book_shows():
    import subprocess
    import sys

    example = LAB / "lumen-py" / "examples"
    result = subprocess.run(
        [sys.executable, example / "search.py"],
        cwd=LAB,
        capture_output=True,
        text=True,
        check=True,
    )
    expected = (example / "search.out").read_text(encoding="utf-8")
    assert result.stdout == expected
