"""Questions that your answers answer (thread "Fix talk options that ignore
the question", 2026-11-28).

The press, the boss and the parents ask from a bank of thousands of written
questions, but the answers you can give were one fixed set per topic, so a
reporter could ask how you handle a family that wants guarantees and the
answer on offer was "We'll recruit everywhere." This file holds what each
asking part's answers are, and for the press's open topics the kinds of
question (angles) each with answers of its own. `angles.py sort` has the
model sort every question version by what it really asks (an angle, or
"none" when no answer on offer answers it); `angles.py write` writes the
bank: the angle parts and their answers to `press_angles.txt`, and drops the
questions nothing answers from the files they came from.

The answers keep each topic's moves and what they do in the game (the bar
you set, the fence, the bulletin board): only the words follow the question.
Your own answer lines are `press.a.<topic>.<angle>.<pick>`; a version whose
fact is missing is skipped, so each has a version without names.
"""

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LINES = ROOT / 'crates/afm-engine/data/lines'
STATE = Path(os.environ.get('AFM_ANGLES_STATE', '/mnt/project-files/afm/talk-angles'))
OUT = LINES / 'press_angles.txt'

# ---------------------------------------------------------------------------
# The press's open topics: angles, each with your answers by pick (the
# pick's move, tone and what it does stay the topic's own in press.rs).

PRESS = {
    'vision': {
        'picks': ['Promise (raises the bar you are judged by)', 'Tell him straight (lowers what people expect)',
                  'Praise (warm, safe)'],
        'angles': {
            'expect': ('What fans should expect, what a good first season is, a number of wins',
                       [["We're here to win championships. Not someday. Now.",
                         "Expect to win. This year, not three years from now."],
                        ["It's a process. We'll build it the right way.",
                         "Year one is about the foundation. The wins follow the work."],
                        ["I want a team this town is proud of, on and off the field.",
                         "Expect a team that plays hard and represents {team} the right way."]]),
            'timeline': ('How long it takes, how quickly you can turn it around, rebuild or win now, patience',
                         [["There's no rebuild here. We expect to win right away.",
                           "Quickly. I didn't come here to wait."],
                          ["It takes time to build it right, and I won't skip steps. Judge us in a couple of years.",
                           "It takes a few recruiting classes. I'd rather build it once than build it twice."],
                          ["However long it takes, people here will be proud of how we do it."]]),
            'rival': ('Closing the gap with the rival or the best team around, the rival as the measuring stick',
                      [["We're not here to close the gap with {rival}. We're here to beat them, starting this year.",
                        "We're not here to close the gap. We're here to pass them, starting this year."],
                       ["{rival} earned where they are. We close that gap one class and one season at a time.",
                        "They earned where they are. We close that gap one class and one season at a time."],
                       ["We'll worry about us. Build a team this place is proud of and the gap takes care of itself."]]),
            'believe': ('Why people should believe you, after years of promises; what you know that others did not',
                        [["Because this time we win. Hold me to it."],
                         ["I'm not asking anyone to believe a speech. Watch how we work and judge us on that."],
                         ["Because I'm going to earn it, on the field and in this community."]]),
            'identity': ('What your team will look like and be about, the first thing you change, your first message',
                         [["Tough, physical, and winning. Starting this year."],
                          ["Disciplined and well coached. It'll take time to look the way I want, and that's fine."],
                          ["A team that plays hard, handles itself right, and makes this town proud."]]),
            'bosses': ('What the administration, the school or ownership expects of you and how soon',
                       [["They expect to win now. So do I."],
                        ["They know it's a build. We agreed to do it the right way, and they'll give it time."],
                        ["They want a program everybody here can be proud of. That's what I want too."]]),
        },
    },
    'oldcoach': {
        'picks': ['Praise (honors the last coach; his players warm to you)',
                  'Deflect (a clean break; his loyalists notice)'],
        'angles': {
            'legacy': ("What the last coach built, following him, his shadow or standard, being compared to him",
                       [["{old_last} built a lot here, and I'm grateful for it.",
                         "A lot was built here before me, and I'm grateful for it."],
                        ["That's the past. I'm here to talk about what's next."]]),
            'keep': ("What you keep from the last staff: the system, traditions, the roster's fit, his assistants",
                     [["A lot of what {old_last} built stays. You don't throw out what works.",
                       "A lot of what was built here stays. You don't throw out what works."],
                      ["We'll do it our way, and that starts today."]]),
            'contact': ("Whether you have talked to the last coach, his advice, your relationship with him",
                        [["I have a lot of respect for {old_last}, and that door is always open.",
                          "I have a lot of respect for the man, and that door is always open."],
                         ["Whatever's between {old_last} and me stays between us. Today is about this team.",
                          "Whatever's between the two of us stays between us. Today is about this team."]]),
            'critique': ("What the last coach got wrong, whether he was pushed out or treated unfairly, "
                         "whether you are better than him",
                         [["I'm not going to criticize {old_last}. A lot of good was done here.",
                           "I'm not going to criticize the last staff. A lot of good was done here."],
                          ["I'm not going to grade the last staff. I'm here to talk about what's next."]]),
            'loyal': ("Winning over the players, fans and town who loved the last coach; players who miss him",
                      [["Those players loved {old_last} for good reasons. I'll earn their trust the same way.",
                        "Those players had good reasons to love the last staff. I'll earn their trust the same way."],
                       ["I'll earn them the way anybody does: by what we do from here."]]),
        },
    },
    'recruiting': {
        'picks': ['Promise (the in-state fence: you will keep the state\'s players home)',
                  'Tell him straight (plain, neutral)'],
        'angles': {
            'state': ('Keeping the state\'s players home, where you recruit hardest, the state\'s high school coaches',
                      [["We're going to build a fence around this state.",
                        "The best players in this state stay home. That starts now."],
                       ["We'll recruit everywhere. Best players we can find."]]),
            'pitch': ('How you sell the program, its selling points, winning recruiting battles against bigger schools',
                      [["The best players in this state belong here, and we're going to tell every one of them that."],
                       ["We sell what's real: playing time, development and a degree. The right kids will come."]]),
            'family': ('What you tell parents and families, families who want guarantees or promises',
                       [["Every family in this state is going to hear from us first. That I can promise."],
                        ["I don't promise playing time to anybody. I promise an honest chance to earn it, and the truth."]]),
            'approach': ('Your recruiting philosophy, what you look for, how you evaluate, the portal against high '
                         'school, junior colleges, rankings, character',
                         [["We start at home. The players in this state come first, and we'll go get them."],
                          ["Best players we can find, wherever they are. Fit matters more than stars."]]),
            'class': ('Holding the current class together, the old staff\'s commits, the signing day window',
                      [["We're keeping this state's kids home, starting with this class."],
                       ["We'll call every one of them and tell them the truth. Some stay, some go. That's recruiting."]]),
        },
    },
    'rival': {
        'picks': ['Promise (you will beat them: bulletin-board material)',
                  'Praise (respect for the opponent: nothing for their wall)'],
        'angles': {
            'week': ('What the game means, how you approach the week, the intensity, whether it is personal, '
                     'how you see it playing out',
                     [["We're going to go beat them. Put that wherever you want."],
                      ["They're a good football team. It'll be a great game."]]),
            'history': ('The series and its history, turning the series around, the trophy',
                        [["The series turns this year. You can write that down."],
                         ["There's a lot of history in this one, and they've earned their share of it. This is a new year."]]),
            'them': ('The rival team and its coach: how good they are, what you admire, what they will do, '
                     'whether their coach has you figured out',
                     [["They're good. We're going to beat them anyway."],
                      ["They're well coached and they play hard. You have to respect that."]]),
            'players': ('Your players and the emotion: keeping them level, how they feel about the rival, '
                        'the young players and the atmosphere, being careful what you say',
                        [["Our guys know what this one means. We're going to go take it."],
                         ["We'll keep it about football. They're a good team, and our guys respect that."]]),
        },
    },
    'hotseat': {
        'picks': ['Deflect (the standard non-answer)', 'Fire back (at the critics)',
                  'Take the blame (you own the record)'],
        'angles': {
            'job': ('Your job and future: will you be back, coaching to save your job, support from your bosses',
                    [["I'm not worried about my job. I'm worried about this week."],
                     ["The people writing my obituary have never coached a down."],
                     ["The record is the record. I own it, and I'll answer for it."]]),
            'noise': ('The criticism and noise: talk radio, social media, frustrated fans, calls for change',
                      [["I don't read it. All my attention is on this week."],
                       ["The people writing that have never coached a down."],
                       ["People have every right to be frustrated. The record is on me."]]),
            'fix': ("What's wrong and the fix: the plan, which side of the ball, the play caller, what is left to play for",
                    [["We're working on it every day. That's all I'm going to get into."],
                     ["We know what's wrong, and the people outside this building don't."],
                     ["It starts with me. I have to coach better, and I will."]]),
            'room': ('The locker room: do you still have it, the effort, how the players are holding up, who leads',
                     [["They're working. That's all I'll say about it."],
                      ["Anybody who says we've lost the room hasn't been in it."],
                      ["If they're not where they need to be, that's on me."]]),
            'self': ('You personally: how it weighs on you, your family, whether the job is harder than you thought',
                     [["I'm fine. This isn't about me, it's about the team."],
                      ["I've been doing this a long time. I don't need anybody's sympathy."],
                      ["It weighs on me. It should. The record is mine."]]),
        },
    },
}

# The press's topics whose answers the game builds from the facts (press.rs):
# questions only kept when those answers answer them.
FILTER = {
    'press.q.battle': 'A quarterback competition between two named players. Your answers: name one the starter in '
                      'public; say it is open and both will compete; "I\'m not going to get into the depth chart."',
    'press.q.injury': 'A starter who is out hurt (named). Your answers: the injury and how many weeks he will miss; '
                      '"Day to day" or "We\'ll let the doctors speak to the timeline."',
    'press.q.lastgame': 'The game you just played. After a win: "That\'s on the players. They earned it." or '
                        '"We left a lot out there. We can play better." After a loss: "That\'s on me. I have to '
                        'coach better.", "We didn\'t execute. Simple as that." or "<your key player> has to play '
                        'better. Period." A line tagged result=win is judged on the win answers, result=loss on '
                        'the loss answers, an untagged line must fit both.',
    'press.q.player': 'Your key player (named, usually the quarterback). Your answers: "<him> is one of the best '
                      'players I\'ve coached."; "<him> knows what he has to do better."; "I\'m not going to '
                      'single anyone out."',
    'press.q.trouble': 'A player of yours in legal or off-field trouble (named, the charge when known). Your '
                       'answers: "We\'re aware of it, it\'s being handled / I\'ll let the process work"; "He\'s '
                       'suspended indefinitely. We hold our players to a standard."; "He\'s a good kid. Let the '
                       'process play out."',
    'parents.playing_time': 'A parent at the high school parents\' night, about playing time. Your answers: "Every '
                            'position is open. The best player plays, and I\'ll tell your son why."; "Your sons are in '
                            'good hands. My door is open, any time."; "Playing time is between me and the player. '
                            'Not the parents."',
}

# The boss's midseason opener: your answers are where the season stands
# ("We're 4-2, ahead of where you thought / about where we should be / it
# isn't good enough. Here's what I see."), owning a bad stretch, and the
# starters who are out. A question is sorted by what it assumes.
PACE = 'boss.mid.open'
PACE_TEXT = ('Your boss (the athletic director, owner or principal) opens a midseason check-in. Your answers: '
             '"We\'re <record>, ahead of where you thought / about where we should be / and it isn\'t good enough. '
             'Here\'s what I see."; when behind, "I\'m not happy either. Here\'s what changes."; when starters are '
             'out, "We\'ve been without <names>."')

# The boss's other openers: only the questions in them need an answer.
QUESTIONS = {
    'boss.review.good': 'Your boss at the end-of-season review after a season that met every goal. You have no '
                        'answer to give but your own asks, so any question goes unanswered.',
    'boss.review.mixed': 'Your boss at the end-of-season review after a season that missed some goals. Your answers: '
                         '"We fell short of the goal to <goal>. That\'s on me, and here is what changes."; "We hit the '
                         'goal to <goal>. That part of the plan worked."; "What do you need to see from us next year?"',
    'boss.goals.open': 'Your boss sets the season\'s goals (a list on the table). Your answers: "Done. I\'d set them '
                       'higher myself."; "Those are fair. We\'ll get there."; "Give me a year to build this the right '
                       'way."',
}
QUESTIONS['boss.review.bad'] = QUESTIONS['boss.review.mixed']
QUESTIONS['boss.goals.point'] = QUESTIONS['boss.goals.open']

SOURCES = ['press.txt', 'press_more.txt', 'bosses.txt', 'bosses_more.txt', 'ad_run.txt', 'takeover.txt',
           'takeover_more.txt', 'room.txt', 'room_more.txt', 'room_run.txt']


def versions():
    """Every version of each part sorted here, as (file, line number, key, text, tags)."""
    keys = set(f'press.q.{t}' for t in PRESS) | set(FILTER) | {PACE} | set(QUESTIONS)
    out = []
    for name in SOURCES:
        key = ''
        for n, raw in enumerate((LINES / name).read_text().splitlines()):
            line = raw.strip()
            if line.startswith('@key '):
                key = line[5:].strip()
                continue
            if not line or line.startswith('#') or line.startswith('@') or key not in keys:
                continue
            text, _, tags = line.partition(' ~ ')
            out.append((name, n, key, text.strip(), tags.strip()))
    return out


def is_question(text):
    return text.rstrip().endswith('?')


RULES = """You sort a sports game's written lines. In each case below, someone says a line to a football head coach,
and the coach can only answer with the answers listed. Decide, for each numbered line, which answer set answers it.

Pick an answer set when its answers are natural replies to that line: each one responds to what was asked. A
deflection or a refusal to say more counts as a reply when it is about the thing asked ("I'm not going to get into
the depth chart" answers a question about who starts). Answer none when the line asks about something the answers
do not touch, so that any of them would sound like the coach ignored the question (play calling, special teams,
the contract, the film room, a specific unit or play, facilities). Placeholders like {rival} or {player} stand for
names; <him> or <goal> stand for what the game fills in; ~ tags after a line say who may say it or when."""


def prompt_for(key, items):
    if key.startswith('press.q.') and key[8:] in PRESS:
        spec = PRESS[key[8:]]
        sets = '\n'.join(
            f'- {name}: {desc}. Answers: ' + ' | '.join(f'"{a[0]}"' for a in ans)
            for name, (desc, ans) in spec['angles'].items())
        task = (f'A reporter asks the coach at a press conference. The answer sets:\n{sets}\n'
                f'Reply with one of: {", ".join(spec["angles"])}, none.')
    elif key in FILTER:
        task = f'{FILTER[key]}\nReply with: fits (those answers answer it), none.'
    elif key == PACE:
        task = (f'{PACE_TEXT}\nReply with: any (fits whatever the record), good (fits only a season going well), '
                'bad (fits only a season going poorly), none (no answer above answers it).')
    else:
        task = (f'{QUESTIONS[key]}\nThese are questions the boss asks. Reply with: fits (the answers answer it), '
                'none.')
    body = '\n'.join(f'{k + 1}. {t}' + (f' ~ {g}' if g else '') for k, (t, g) in enumerate(items))
    return (f'{RULES}\n\n{task}\n\nThe lines:\n{body}\n\nAnswer with one line per numbered line, exactly '
            '"<number>: <choice>", nothing else.')


def sort(model='claude-sonnet-5-5'):
    sys.path.insert(0, str(Path(__file__).parent))
    from run import client
    c = client()
    STATE.mkdir(parents=True, exist_ok=True)
    done_path = STATE / 'sorted.json'
    done = json.loads(done_path.read_text()) if done_path.exists() else {}
    by_key = {}
    for name, n, key, text, tags in versions():
        if key in QUESTIONS and not is_question(text):
            continue
        if f'{key}\t{text}' in done:
            continue
        by_key.setdefault(key, []).append((text, tags))
    spent = [0, 0]
    jobs = []
    for key, items in by_key.items():
        # One version written twice (two files) is sorted once.
        seen, uniq = set(), []
        for t, g in items:
            if t not in seen:
                seen.add(t)
                uniq.append((t, g))
        jobs += [(key, uniq[a:a + 80]) for a in range(0, len(uniq), 80)]
    import threading
    from concurrent.futures import ThreadPoolExecutor
    lock = threading.Lock()

    def one(job):
        key, chunk = job
        r = c.messages.create(model=model, max_tokens=12000,
                              messages=[{'role': 'user', 'content': prompt_for(key, chunk)}])
        text = ''.join(b.text for b in r.content if getattr(b, 'type', '') == 'text')
        got = {}
        for line in text.splitlines():
            m = re.match(r'\s*(\d+)\s*[:.]\s*([a-z]+)', line)
            if m:
                got[int(m.group(1))] = m.group(2)
        with lock:
            spent[0] += r.usage.input_tokens
            spent[1] += r.usage.output_tokens
            for k, (t, _) in enumerate(chunk):
                if k + 1 in got:
                    done[f'{key}\t{t}'] = got[k + 1]
            done_path.write_text(json.dumps(done, indent=0))
            print(f'{key} {len(got)}/{len(chunk)} (tokens in {spent[0]}, out {spent[1]})', flush=True)

    with ThreadPoolExecutor(8) as ex:
        list(ex.map(one, jobs))
    print(f'Done. Tokens in {spent[0]}, out {spent[1]}.')


def write():
    done = json.loads((STATE / 'sorted.json').read_text())
    # The angle parts and your answers.
    parts = {}
    drop = set()
    for name, n, key, text, tags in versions():
        if key in QUESTIONS and not is_question(text):
            continue
        got = done.get(f'{key}\t{text}')
        if got is None:
            continue
        line = text + (f' ~ {tags}' if tags else '')
        if key.startswith('press.q.') and key[8:] in PRESS:
            drop.add((name, n))
            if got in PRESS[key[8:]]['angles']:
                parts.setdefault(f'{key}.{got}', []).append(line)
        elif key == PACE:
            if got == 'none':
                drop.add((name, n))
            elif got in ('good', 'bad'):
                parts.setdefault(('pace', name, n), got)
        elif got == 'none':
            drop.add((name, n))
    out = ['# The press\'s questions by what they ask, and your answers to each (thread "Fix talk options that',
           '# ignore the question", 2026-11-28; written by tools/linebank/angles.py from the press bank, sorted by',
           '# the model). A reporter\'s question is one angle of its topic, and the answers on offer are that',
           '# angle\'s: press.q.<topic>.<angle> the question, press.a.<topic>.<angle>.<pick> your words for each',
           '# pick (its move and what it does stay the topic\'s own, folk/press.rs). Format in folk/voice.rs.', '']
    for topic, spec in PRESS.items():
        for angle, (desc, answers) in spec['angles'].items():
            out.append(f'# {topic}, {angle}: {desc}.')
            out.append(f'@key press.q.{topic}.{angle}')
            out.extend(parts.get(f'press.q.{topic}.{angle}', []))
            for k, vs in enumerate(answers):
                out.append(f'@key press.a.{topic}.{angle}.{k}')
                out.extend(vs)
            out.append('')
    OUT.write_text('\n'.join(out))
    # What nothing answers yet, kept for a run that writes their answers.
    left = {}
    for name, n, key, text, tags in versions():
        if done.get(f'{key}\t{text}') == 'none':
            left.setdefault(key, set()).add(text + (f' ~ {tags}' if tags else ''))
    (STATE / 'unanswered.txt').write_text(
        '# Questions with no answer on offer yet (angles.py write), by part.\n' +
        ''.join(f'@key {k}\n' + ''.join(f'{t}\n' for t in sorted(v)) + '\n' for k, v in sorted(left.items())))
    # The sources: drop what nothing answers, and gate the boss's questions
    # that assume how the season is going.
    for name in SOURCES:
        path = LINES / name
        rows = path.read_text().splitlines()
        new = []
        for n, raw in enumerate(rows):
            if (name, n) in drop:
                continue
            pace = parts.get(('pace', name, n))
            if pace:
                gate = '!pace=behind' if pace == 'good' else '!pace=ahead'
                raw = f'{raw} {gate}' if ' ~ ' in raw else f'{raw} ~ {gate}'
            new.append(raw)
        # A part left with no versions loses its key line too.
        path.write_text(drop_empty('\n'.join(new) + '\n'))
    counts = {}
    for k, v in done.items():
        key, _ = k.split('\t', 1)
        counts.setdefault(key, {}).setdefault(v, 0)
        counts[key][v] += 1
    for key in sorted(counts):
        print(key, dict(sorted(counts[key].items())))


def drop_empty(text):
    rows = text.split('\n')
    out = []
    for k, r in enumerate(rows):
        if r.startswith('@key '):
            nxt = next((x for x in rows[k + 1:] if x.strip() and not x.startswith('#')), '')
            if nxt.startswith('@key ') or not nxt:
                continue
        out.append(r)
    return '\n'.join(out)


if __name__ == '__main__':
    cmd = sys.argv[1] if len(sys.argv) > 1 else ''
    if cmd == 'sort':
        sort(*sys.argv[2:3])
    elif cmd == 'write':
        write()
    else:
        sys.exit('angles.py sort [model] | write')
