"""Matrix of reply x pair x mic x language for target.pick. Run: python workers/test_target.py"""
import itertools, os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from target import pick

LANGS = ["vi", "en", "zh", "de", "ja", "fr", "ko"]
REPLIES = ["auto"] + LANGS

class Matrix(unittest.TestCase):
    def test_a_chosen_reply_is_always_the_target_when_not_in_mic_mode(self):
        for reply, lang, pair_on in itertools.product(REPLIES[1:], LANGS, [True, False]):
            for pair in ([], ["en", "zh"], ["vi", "en"]):
                with self.subTest(reply=reply, lang=lang, pair_on=pair_on, pair=pair):
                    self.assertEqual(pick(lang, reply, False, pair_on, pair, "en"), reply)

    def test_vietnamese_reply_never_goes_to_another_language_even_with_pair(self):
        for lang, pair_on in itertools.product(LANGS, [True, False]):
            with self.subTest(lang=lang, pair_on=pair_on):
                self.assertEqual(pick(lang, "vi", False, pair_on, ["en", "zh"], "en"), "vi")

    def test_auto_keeps_vietnamese_unless_two_people_speak_two_languages(self):
        self.assertEqual(pick("vi", "auto", False, True, ["en", "zh"], "en"), "vi")
        self.assertEqual(pick("en", "auto", False, True, ["en"], "en"), "vi")
        self.assertEqual(pick("en", "auto", False, True, ["en", "zh"], "en"), "zh")
        self.assertEqual(pick("zh", "auto", False, True, ["en", "zh"], "zh"), "en")
        self.assertEqual(pick("en", "auto", False, False, ["en", "zh"], "en"), "vi")

    def test_mic_mode_sends_vietnamese_to_the_reply_and_foreign_back(self):
        self.assertEqual(pick("vi", "en", True, True, [], "zh"), "en")
        self.assertEqual(pick("vi", "auto", True, True, [], "zh"), "zh")
        self.assertEqual(pick("en", "en", True, True, [], "zh"), "vi")
        self.assertEqual(pick("zh", "auto", True, True, [], "zh"), "vi")

    def test_every_pair_of_languages_is_covered(self):
        n = 0
        for lang, reply in itertools.product(LANGS, REPLIES):
            pick(lang, reply, False, True, ["en", "zh"], "en"); n += 1
        self.assertEqual(n, len(LANGS) * len(REPLIES))

if __name__ == "__main__":
    unittest.main(verbosity=1)
