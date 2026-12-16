import json
from unittest import TestCase
from check_floors import check


class FloorChanges(TestCase):
    def test_a_baseline_cannot_be_deleted_or_lowered_in_a_pull_request(self):
        old = {"core": {"lines": [5, 5]}}
        self.assertTrue(check(old, None))
        self.assertTrue(check(old, json.dumps({"core": {"lines": [5, 6]}})))
        self.assertFalse(check(old, json.dumps({"core": {"lines": [6, 6]}})))
