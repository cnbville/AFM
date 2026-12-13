"""Promises in your own words, spoken with no key (custom promises lane PW5; Cain agreed to the design 2026-12-06
and said "start with PW1-PW5" 2026-12-09): his lines, and his family's, at every moment of a promise you gave him,
by what the promise is about. Before this, a promise of parts was answered by the stock `talk.reply.promise` lines,
his ask for your word by a line in code, and a kept or broken promise by a plain note.

Every part is `promise.<moment>.<family>` (the spec's section 12): the moment is heard (with how far he believes it),
asks, slipping, kept, broken, reason (he hears the real reason and takes it) or unfair (a reason he doesn't accept);
the family is what the promise is about (`world/folk/parts/speak.rs`, `Family`). `{promise}` is the promise in the
speaker's own voice, filled by the game from the promise's parts ("I'd start this season" in his mouth, "he'd start
this season" in his family's). The code's own wording stays each part's fallback.

Run it with `run.py --job promises ...`; the lines land in `promise_lines_run.txt`."""
from bank import FACTS
from parts import FACT_WORDS, FILES, Part, PARTS

FAMILY = 'promises'
FILE = 'promise_lines_run.txt'
FILES[FAMILY] = FILE

TARGETS = {}
FACETS = {}

# He never says his own name; his family says it.
TALK = {'coach', 'you', 'team'}
KIN_FACTS = {'name', 'coach', 'you', 'team', 'promise'}

FACT_WORDS['promise'] = FACT_WORDS.get('promise', "what you promised him, in words")
HIS = ("{promise} is what you promised him, in HIS OWN words: a clause that starts lower case, never with 'that', "
       "and reads right only after 'you said', 'you told me', 'you promised (me)', 'when you said' or, the moment "
       "he hears it, 'you're telling me' or 'you're saying' ('I'd start this season', 'Coach Reyes would still be "
       "here next season', 'you wouldn't sign another quarterback this year', 'the school would pay me at least "
       "$40k next year'). Never put it anywhere else in a sentence, never add 'that' before it, and never repeat "
       "its content in your own words next to it (the game may fill in any of the family's examples).")
KIN = ("{promise} is what you promised their son, in THEIR words: a clause that starts lower case, never with "
       "'that', and reads right only after 'you said', 'you told us', 'you promised (us)', 'when you said', "
       "'you're telling us' or 'you're saying' ('he'd start this season', 'you'd take care of him', 'Coach Reyes "
       "would still be his coach next season'). Never put it anywhere else, never add 'that' before it.")

# What each family's promises are about, and how {promise} reads in his mouth.
FAMILIES = {
    'role': ("his playing time and how you use him: that he starts, his share of the snaps, his touches, a season "
             "line, practicing with the ones, how you use him, an early chance, that he won't redshirt",
             "'I'd start this season', 'I'd get more touches this season', 'I'd play at least 40 percent of the "
             "snaps on my side of the ball this season', 'I'd practice with the first team this season', 'I "
             "wouldn't redshirt'", None),
    'position': ("the position he plays: that he stays at his position, or that you move him to the one he wants",
                 "'I'd stay at corner', 'you'd move me to safety'", None),
    'captain': ("being a captain: that he'd be one of your captains", "'I'd be a captain this season'", None),
    'place': ("his place on the team: that he keeps his spot, his scholarship, his starting job or his role, or "
              "that you won't trade him",
              "'I'd keep my place on the team next season', 'I'd keep my scholarship', 'I'd keep my starting "
              "job', 'you wouldn't trade me this season'", None),
    'staff': ("the staff: that his position coach or a coordinator stays on your staff, or that you stay head "
              "coach here",
              "'Coach Reyes would still be my position coach next season', 'you'd still be head coach here next "
              "season'", None),
    'scheme': ("the scheme: that your team runs an offense, a front or a coverage he fits",
               "'we'd run the spread offense next season', 'we'd play a 3-4 front this season'", None),
    'money': ("his money: what the school pays him next year (college revenue share or NIL), or a new contract "
              "(the NFL)",
              "'the school would pay me at least $40k next year', 'you'd sign me to a new contract'",
              {'college', 'nfl'}),
    'academics': ("school: that he graduates, or that he stays eligible",
                  "'I'd graduate by May 2028', 'I'd stay eligible this season'", {'college'}),
    'roster': ("who else you bring in: that you won't sign another man at his spot, or that you'll bring in help "
               "around him",
               "'you wouldn't sign another quarterback this year', 'you'd bring in a starter at tackle'", None),
    'draft': ("the draft: that your club takes him, or takes him by a round (an NFL club to a draft prospect)",
              "'you'd take me in the first round', 'you'd take me by round 3', 'you'd draft me'",
              {'college', 'nfl'}),
    'work': ("the work you put him on to develop: a skill project, a body project or a focus in practice",
             "'you'd put me on a skill project', 'you'd put me on a body project', 'you'd give me a focus in "
             "practice'", None),
    'building': ("a building on your campus: that a new room (a weight room, an indoor facility, a locker room) is "
                 "built by a day", "'the new weight room would be built by next season'", None),
    'care': ("care, in vague words: that you'd take care of him (his place, his money, his scholarship, how "
             "he's treated), with nothing more exact in it",
             "'you'd take care of me', 'you'd look after me'", None),
}

BANDS = {
    'good': "he believes you: grateful, locked in, ready to hold you to it, never gushing",
    'flat': "he isn't sure: he has heard words before and wants to see it happen; polite, measured",
    'bad': "he doubts you: guarded or skeptical (maybe a promise broken before, maybe the roster says otherwise), "
           "still respectful to his head coach",
}

NEVER = (" Never name which reason it was (his grades, his effort, a rule, his conduct, his progress): the game "
         "doesn't tell him which one, so say 'my part', 'what I didn't do', 'what you saw', 'what happened' or "
         "nothing at all.")


def _add(key, who, facts, note, target, levels=None, words=(4, 26)):
    unknown = [f for f in facts if f not in FACTS]
    assert not unknown, (key, unknown)
    PARTS[key] = Part(key, FAMILY, who, facts, note, levels=levels, words=words)
    PARTS[key].phrase_cap = False
    TARGETS[key] = target


def _about(fam):
    what, eg, _ = FAMILIES[fam]
    return (f"The promise is about {what}. In his mouth {{promise}} reads like {eg}. {HIS} The same part is said for "
            "every promise of this kind, so outside {promise} a line never says which one it was (no start, snaps, "
            "position, scholarship, coach, building or the like in its own words): 'it', 'what you told me' or "
            "'your word' stand for it.")


for fam, (what, eg, levels) in FAMILIES.items():
    # --- heard: his answer the moment you give him your word, by how far he believes it -----------------------
    for band, bd in BANDS.items():
        _add(f'promise.heard.{fam}.{band}', 'player', TALK | {'promise'},
             f"A player of yours answers the moment you, his head coach, give him your word, in your office or in a "
             f"meeting. {_about(fam)} How it landed: {bd}. Most lines don't need {{promise}} (he just heard it); "
             "about one in four repeats it back after 'you're telling me', 'you're saying' or 'you said'.",
             20, levels=levels, words=(3, 24))
    if fam == 'care':
        # Vague words are judged only when you go plainly against them: no slipping, no kept.
        pass
    else:
        # --- slipping: he comes to you because the promise isn't happening ------------------------------------
        _add(f'promise.slipping.{fam}', 'player', TALK | {'promise'},
             "A player of yours walks into your office because a promise you made him is slipping: it isn't "
             f"happening, and time is running out. These are his first words. {_about(fam)} Worried, frustrated or "
             "blunt, never rude; he wants to know where it stands. About half the lines use {promise}.",
             30, levels=levels, words=(6, 28))
        # --- kept: it came true ------------------------------------------------------------------------------
        _add(f'promise.kept.{fam}', 'player', TALK | {'promise'},
             "What a player of yours tells you once a promise you made him came true. "
             f"{_about(fam)} Grateful, proud or quietly moved; it built trust. Never gushing, never a speech. "
             "About half the lines use {promise}.", 30, levels=levels, words=(4, 26))
    # --- broken: it broke and he takes no reason for it ---------------------------------------------------------
    _add(f'promise.broken.{fam}', 'player', TALK | {'promise'},
         "What a player of yours tells you after a promise you made him broke, with no reason he takes for it. "
         f"{_about(fam)} Hurt, angry or let down, and still a player talking to his head coach (no threats, "
         "no swearing); some say what it does to his trust. About half the lines use {promise}.",
         36, levels=levels, words=(4, 28))
    # --- the real reason: he hears why, and takes it --------------------------------------------------------
    _add(f'promise.reason.{fam}', 'player', TALK | {'promise'},
         "A promise you made a player of yours broke (or is about to), and you told him the real reason: something "
         "on his side of it. He takes it, maybe grudgingly: he doesn't like it, but he understands, and some own "
         f"their part. {_about(fam)}{NEVER} About a third of the lines use {{promise}}.",
         30, levels=levels, words=(4, 26))
    # --- a reason he doesn't accept --------------------------------------------------------------------------
    _add(f'promise.unfair.{fam}', 'player', TALK | {'promise'},
         "A promise you made a player of yours broke, and you gave him a reason, but he doesn't accept it: to him "
         "it's an excuse, you knew all that when you promised, or it isn't on him. Firm and hurt, still a player "
         f"talking to his head coach. {_about(fam)}{NEVER} About a third of the lines use {{promise}}.",
         30, levels=levels, words=(5, 28))

# --- his family: their answer when you give your word in front of them, and to the real reason ------------------
KIN_BANDS = {
    'good': "they believe you: relieved, grateful, they will hold you to it, never gushing",
    'flat': "they aren't sure: they have heard words before and want to see it happen; polite, measured",
    'bad': "they doubt you: guarded or skeptical, still civil to their son's head coach",
}
KIN_ABOUT = ("You are a head coach; a player's parent or guardian speaks (a family meeting, a call, a home "
             f"visit, the parents' meeting). {{name}} is their son's first name. {KIN} The same part is said for "
             "every promise, about anything (his playing time, his scholarship, a coach staying, care), so outside "
             "{promise} a line never says what was promised: 'it', 'what you told us' or 'your word' stand for it.")
for band in BANDS:
    _add(f'promise.heard.kin.{band}', 'parent', KIN_FACTS,
         f"{KIN_ABOUT} You just gave your word in front of the family about their son. How it landed: "
         f"{KIN_BANDS[band]}. Most lines don't need "
         "{promise}; about one in four repeats it back.", 30, words=(3, 24))
_add('promise.reason.kin', 'parent', KIN_FACTS,
     f"{KIN_ABOUT} A promise you made their son broke (or is about to), and you told the family the real reason: "
     "something on his side of it. They take it: not happy, but they understand, and some say they'll talk to "
     f"him.{NEVER}", 30, words=(4, 26))
_add('promise.unfair.kin', 'parent', KIN_FACTS,
     f"{KIN_ABOUT} A promise you made their son broke, and you gave the family a reason, but they don't accept it: "
     f"an excuse, you knew all that when you promised, or it isn't on him. Firm, protective, still civil.{NEVER}",
     30, words=(5, 28))

# --- his ask for your word (custom promises lane PW4) ---------------------------------------------------------------
_add('promise.asks.staff', 'player', TALK | {'pc'},
     "A player of yours asks you, his head coach, whether his position coach, {pc}, will still be here next "
     "season: people are saying {pc} could leave (a job somewhere else, a promotion). He wants your word. One "
     "question, respectful; he may say why it matters to him. {pc} is 'Coach' and a last name ('Coach Reyes'); "
     "never 'the {pc}'.", 40, words=(8, 32))
_add('promise.asks.roster', 'player', TALK | {'spot'},
     "A player of yours asks you, his head coach, whether you're bringing in anybody else at his spot ({spot}) in "
     "this class, high school or the portal, now that somebody committed there. He wants your word. One question, "
     "respectful; he may say why it matters to him. {spot} is his position as people say it, lower case "
     "('receiver').", 40, words=(8, 32))

if __name__ == '__main__':
    import collections
    c = collections.Counter('.'.join(k.split('.')[:2]) for k in TARGETS)
    print(len(TARGETS), 'parts,', sum(TARGETS.values()), 'versions', dict(c))
