"""The harness's engine choice (ATELIER_BROWSERS). Pure Python: no build, server or browser."""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness


class Engines(unittest.TestCase):
    def test_default_is_chromium_and_firefox(self):
        self.assertEqual(harness.engines(None), ["chromium", "firefox"])
        self.assertEqual(harness.engines(""), ["chromium", "firefox"])

    def test_webkit_is_opt_in_and_order_is_kept(self):
        self.assertEqual(harness.engines("chromium,firefox,webkit"), ["chromium", "firefox", "webkit"])
        self.assertEqual(harness.engines(" WebKit , chromium "), ["webkit", "chromium"])
        self.assertEqual(harness.engines("webkit,webkit"), ["webkit"])

    def test_an_unknown_engine_is_an_error(self):
        with self.assertRaises(ValueError):
            harness.engines("chromium,safari")


if __name__ == "__main__":
    unittest.main()
