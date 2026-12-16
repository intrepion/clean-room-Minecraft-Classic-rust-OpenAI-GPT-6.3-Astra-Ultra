import unittest

from desktop_bench import submissions, assign


def window():
    return """[01:02:03.000001] xdg_wm_base#14.get_xdg_surface(new id xdg_surface#21, wl_surface#20)
[01:02:03.000002] wl_surface#20.commit()
[01:02:03.000003] wl_surface#20.attach(wl_buffer#31, 0, 0)
[01:02:03.000011] wl_surface#20.commit()
[01:02:03.002010] wl_surface#42.attach(wl_buffer#19, 0, 0)
[01:02:03.002011] wl_surface#42.commit()
[01:02:03.012011] wl_surface#20.attach(wl_buffer#36, 0, 0)
[01:02:03.012345] wl_surface#20.commit()
"""


class Trace(unittest.TestCase):
    def test_only_commits_with_a_fresh_buffer_from_the_game(self):
        self.assertEqual(submissions((window()*2).splitlines(), 2), [[12.334], [12.334]])

    def test_incomplete_trace(self):
        with self.assertRaises(ValueError):
            submissions(window().splitlines(), 3)

    def test_ignores_warmup_then_uses_recorded_order(self):
        data = [{"samples": [{"order": 1}]}, {"samples": [{"order": 0}]}]
        assign(data, [[10], [11], [12], [13]])
        self.assertEqual(data[0]["samples"][0]["submit_ms"], [13])
        self.assertEqual(data[1]["samples"][0]["submit_ms"], [12])
        with self.assertRaises(ValueError):
            assign(data, [[10]])
