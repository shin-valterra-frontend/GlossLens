"""Which language a clause is translated into (speech.py uses it). Kept apart so the rules can be tested without the models.

reply   the owner's choice: "auto" or a language code
mic     two-way mode: Vietnamese goes to the reply language (auto: the last foreign one), foreign goes back to Vietnamese
pair    two people speaking two languages: each is translated into the other, but only with the reply on auto
"""

def pick(lang, reply, mic, pair_on, pair, foreign):
    """The target language of one clause. `pair` is the sorted list of the foreign languages heard lately."""
    if mic:
        return "vi" if lang != "vi" else (foreign if reply == "auto" else reply)
    to = "vi" if reply == "auto" else reply
    if lang != "vi" and pair_on and len(pair) == 2 and lang in pair and reply == "auto":
        to = pair[1] if lang == pair[0] else pair[0]
    return to
