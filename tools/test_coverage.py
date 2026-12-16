from unittest import TestCase
from coverage_gate import compare


class CoverageContract(TestCase):
    def test_aggregate_gain_cannot_hide_a_drop(self):
        base = {"engine": {"lines": [99, 100]}, "desktop": {"lines": [80, 100]}}
        head = {"engine": {"lines": [989, 1000]}, "desktop": {"lines": [99, 100]}}
        self.assertEqual(compare(base, head), ["engine.lines fell from 99/100 to 989/1000"])

    def test_branchless_is_distinct_from_a_missing_report(self):
        self.assertEqual(compare({"core": {"branches": [0, 0]}}, {}),
                         ["core.branches missing"])
        self.assertFalse(compare({"core": {"branches": [0, 0]}},
                                 {"core": {"branches": [1, 1]}}))
        self.assertTrue(compare({"core": {"branches": [1, 1]}},
                                {"core": {"branches": [0, 0]}}))

    def test_files_are_counted_in_their_component_only(self):
        from coverage_gate import summarize
        def file(path, covered):
            return {"filename": path, "summary": {
                "lines": {"covered": covered, "count": 4}}}
        raw = {"data": [{"files": [file("/repo/crates/engine/src/lib.rs", 3),
                                  file("/repo/crates/engine/src/world.rs", 4),
                                  file("/repo/crates/engine/tests/unit.rs", 4),
                                  file("/repo/crates/engine/src/../../shared_tests.rs", 4),
                                  file("/repo/crates/engine-extra/src/lib.rs", 4)]}]}
        self.assertEqual(summarize(raw, "/repo", ["crates/engine"], "lines"),
                         {"crates/engine": {"lines": [7, 8]}})
