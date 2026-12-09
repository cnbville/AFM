"""Every question its own answers (logic lane L5, talks; GAPS "About 4,100
press and boss questions have no answer written yet", 2026-12-09).

The press, the boss and the parents ask from a bank of thousands of
written questions, but the answers you could give were one fixed set per
topic (or, since thread "Fix talk options that ignore the question",
2026-11-28, per angle of five open topics). `angles.py` kept only the
questions those answers answer and set the other 4,110 aside in the
project folder (`afm/talk-angles/unanswered.txt`). Their answers were
written by hand in thread "Answer the press and boss questions"
(2026-12-09) and kept in the project folder (`afm/talk-angles/l5/`):

- `ans/<part>.txt`: a question's own answers, one line a question
  (`index|answer for pick 0|answer for pick 1|...`), the index its place
  in its part in `unanswered.txt`; `*_fix*.txt` lines replace them.
- `ang/<part>.py` with `ang/*_assign.py`: angles, a kind of question with
  answers of its own (two versions a pick), and which questions ask it.

This file writes them into `crates/afm-engine/data/lines/asked.txt`: each
question goes under an angle of its part (`<part>.<angle>`, its own id for
a question with answers of its own) and each answer under
`<answers>.<angle>.<pick>`. `voice::Pen::ask` picks among a part and its
angles by how many questions each can ask; the scene offers the angle's
answers in place of its fixed words, keeping each pick's move and what it
does. An "after" answer is said after the sentence the code builds from
the world (the injury and the weeks, the case's step, the record, the men
out, the goal), so the facts stay the world's.

    python3 tools/linebank/asked.py            # writes the bank file
"""

import hashlib
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'crates/afm-engine/data/lines/asked.txt'
STATE = Path(os.environ.get('AFM_ANSWERS_STATE', '/mnt/project-files/afm/talk-angles'))
SOURCE = STATE / 'unanswered.txt'
SRC = STATE / 'l5'

# Each asking part: its answers' part and its picks' keys (in the order the
# source files give them). Picks marked * are said after the code's own
# sentence.
PARTS = {
    'press.q.vision': ('press.a.vision', ['0', '1', '2']),
    'press.q.oldcoach': ('press.a.oldcoach', ['0', '1']),
    'press.q.recruiting': ('press.a.recruiting', ['0', '1']),
    'press.q.rival': ('press.a.rival', ['0', '1']),
    'press.q.hotseat': ('press.a.hotseat', ['0', '1', '2']),
    'press.q.battle': ('press.a.battle', ['0', '1', '2']),
    'press.q.lastgame': ('press.a.lastgame', ['w0', 'w1', 'l0', 'l1', 'l2']),
    'press.q.injury': ('press.a.injury', ['0*', '1']),
    'press.q.player': ('press.a.player', ['0', '1', '2']),
    'press.q.trouble': ('press.a.trouble', ['0*', '1*', '2*']),
    'parents.playing_time': ('parents.a.playing_time', ['0', '1', '2']),
    'boss.mid.open': ('boss.a.mid', ['30*', '31*', '32*']),
    'boss.review.bad': ('boss.a.review', ['50*', '51*', '52']),
    'boss.review.good': ('boss.a.review', ['50*', '51*', '52']),
    'boss.review.mixed': ('boss.a.review', ['50*', '51*', '52']),
    'boss.goals.open': ('boss.a.goals', ['20', '21', '22*']),
    'boss.goals.point': ('boss.a.goals', ['20', '21', '22*']),
}


def load():
    """The questions set aside, by part: [(text, tags)] in file order."""
    out, key = {}, ''
    for raw in SOURCE.read_text().splitlines():
        line = raw.strip()
        if line.startswith('@key '):
            key = line[5:].strip()
            continue
        if not line or line.startswith('#'):
            continue
        text, _, tags = line.partition(' ~ ')
        out.setdefault(key, []).append((text.strip(), tags.strip()))
    return out


def qid(part, text):
    return 'x' + hashlib.md5(f'{part}|{text}'.encode()).hexdigest()[:6]


def rows(path):
    """index -> answers from a `|` file (later files replace earlier rows)."""
    out = {}
    for raw in path.read_text().splitlines():
        if not raw.strip() or raw.startswith('#'):
            continue
        i, *a = raw.split('|')
        out[int(i)] = a
    return out


def keyed_rows(path):
    """(part, index) -> answers from a file whose rows name their part."""
    out = {}
    for raw in path.read_text().splitlines():
        if not raw.strip() or raw.startswith('#'):
            continue
        part, i, *a = raw.split('|')
        out[(part, int(i))] = a
    return out


def module(path):
    env = {}
    exec(path.read_text(), env)
    return env


def assigned(name):
    return module(SRC / 'ang' / name)['A']


def main():
    qs = load()
    # part -> [(angle, [question lines]), ...]; answers -> {angle: [versions a pick]}
    asks = {p: [] for p in PARTS}
    answers = {}

    def own(part, i, picks):
        text, tags = qs[part][i]
        a = qid(part, text)
        asks[part].append((a, [(text, tags)]))
        answers.setdefault(PARTS[part][0], {})[a] = [[x] if x else [] for x in picks]

    def cluster(part, table, which, gate=None):
        groups = {}
        for i, a in sorted(which.items()):
            text, tags = qs[part][i]
            if gate and gate(a) and gate(a) not in tags.split():
                tags = (tags + ' ' + gate(a)).strip()
            groups.setdefault(a, []).append((text, tags))
        for a, lines in groups.items():
            asks[part].append((a, lines))
            answers.setdefault(PARTS[part][0], {})[a] = [v or [] for v in table[a]]

    # A question's own answers.
    for part in ['press.q.vision', 'press.q.oldcoach', 'press.q.recruiting', 'press.q.rival',
                 'press.q.hotseat', 'parents.playing_time']:
        got = rows(SRC / 'ans' / f'{part}.txt')
        fix = {'press.q.vision': ['vision_fix1.txt', 'vision_fix2.txt'], 'press.q.rival': ['rival_fix.txt']}
        for f in fix.get(part, []):
            got.update(rows(SRC / 'ans' / f))
        for i in range(len(qs[part])):
            own(part, i, got[i])

    # The battle: its first 160 its own, the rest by angle.
    bat = rows(SRC / 'ans' / 'press.q.battle.txt')
    for i in range(160):
        own('press.q.battle', i, bat[i])
    b = module(SRC / 'ang' / 'press.q.battle.py')['ANG']
    which = {i: a for a, (_, _, idx) in b.items() for i in idx if i >= 160}
    cluster('press.q.battle', {a: v[1] for a, v in b.items()}, which)

    # The fact-built topics by angle; an angle with no answer for a loss
    # waits for a win.
    lg = module(SRC / 'ang' / 'press.q.lastgame.py')['ANG']
    cluster('press.q.lastgame', lg, assigned('lg_assign.py'),
            gate=lambda a: 'result=win' if lg[a][2] is None else None)
    for part, assign, table in [('press.q.injury', 'inj_assign.py', 'press.q.injury.py'),
                                ('press.q.player', 'player_assign.py', 'press.q.player.py'),
                                ('press.q.trouble', 'trouble_assign.py', 'press.q.trouble.py'),
                                ('boss.mid.open', 'mid_assign.py', 'boss.mid.open.py')]:
        cluster(part, module(SRC / 'ang' / table)['ANG'], assigned(assign))

    # The boss's review and goals, their own.
    for f in ['boss.review.txt', 'boss.goals.txt']:
        for (part, i), a in keyed_rows(SRC / 'ans' / f).items():
            own(part, i, a)

    check(qs, asks, answers)
    write(asks, answers)


def check(qs, asks, answers):
    bad = []
    for part, (ans, picks) in PARTS.items():
        n = sum(len(x[1]) for x in asks[part])
        if n != len(qs[part]):
            bad.append(f'{part}: {n} of {len(qs[part])} questions placed')
        for a, _ in asks[part]:
            got = answers[ans][a]
            if len(got) != len(picks):
                bad.append(f'{part}.{a}: {len(got)} picks, want {len(picks)}')
            for p, v in zip(picks, got):
                for x in v:
                    if '"' in x or not x.strip():
                        bad.append(f'{ans}.{a}.{p}: {x!r}')
    if bad:
        sys.exit('\n'.join(bad[:40]))


def write(asks, answers):
    out = [
        '# Every question its own answers (logic lane L5, 2026-12-09; tools/linebank/asked.py, from the',
        '# hand-written answers in the project folder, afm/talk-angles/l5). A question is one angle of its',
        '# part, <part>.<angle>, and the answers on offer are that angle\'s, <answers>.<angle>.<pick>: the pick',
        '# keeps its move and what it does (folk/press.rs, boss.rs, takeover.rs); only its words follow the',
        '# question. Picks the code builds from the world (an injury, a case, the record, the men out, a goal)',
        '# say these words after its own sentence. An angle named x and six hex digits is one question\'s own.',
        '',
    ]
    for part, (ans, picks) in PARTS.items():
        for a, lines in asks[part]:
            out.append(f'@key {part}.{a}')
            for text, tags in lines:
                out.append(f'{text} ~ {tags}' if tags else text)
            for p, v in zip(picks, answers[ans][a]):
                if not v:
                    continue
                out.append(f'@key {ans}.{a}.{p.rstrip("*")}')
                out.extend(v)
        out.append('')
    OUT.write_text('\n'.join(out) + '\n')
    n = sum(len(l) for x in asks.values() for _, l in x)
    print(f'{OUT.relative_to(ROOT)}: {n} questions')


if __name__ == '__main__':
    main()
