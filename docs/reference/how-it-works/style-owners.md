# Style owners: how it works today

Checked against main at eb67865 on 2026-12-11 (thread "Stop screens sharing style names", before it merged).

## Quick answers

- How do the screens' styles load? Every style file in `app/ui` loads into one page, in `app/ui/index.html`'s link order, so a rule in any file reaches every screen. A class name two screens use is styled by both files, on both screens.
- Who owns a class name? Each style file owns its own prefixes (`gd-` is game day's, `grd-` Ground's) and root words (`tnd`, the Trends page's root). The table is `OWNERS` in `.github/scripts/one_owner.py`; a new style file gets its row there.
- What is shared? Showtime's parts (`st-`, `ui/showtime/showtime.css`), the app's frame (`app/ui/app.css`) and the shared screen layer (`app/ui/screens/core.css`) style names for every screen. A word with no hyphen that no file claims as its root (`on`, `dim`, `up`) is a free modifier.
- Can one screen's file style another screen's part? No. The element a rule styles (the last part of its selector that names a screen's class) must carry one of its own file's classes. Another file's class may stand only around it (an element it sits in) or inside `:not()` and `:has()`. A rule for another screen's part goes in that screen's file, beside the part's own rules (`one_owner.py`, `check_rule`).
- What about a rule meant for every screen? It belongs in the shared files. A screen's file may keep one only with a comment in its paragraph that says why: `/* every screen: ... */`. Today that covers a few app-wide words left where they were, so their order in the cascade stays the same: `.sm` (`groundstaff.css`), `.dim` and `.amber` (`ground.css`), `.teamcell small` (`fo-school.css`), the prep tables and `.st-label.gold` (`training.css`), the drag hints (`pointerdrag.css`), the help marks (`help.css`) and the hiring table's wrapped cells (`hiring.css`).
- Custom properties? A screen's `:root`, `html` or `body` rule sets only its own `--prefix-` names.
- What about marks that land inside any screen's words? Help's football terms (H7) wrap a word where it stands, so the mark is its own element, `<hp-term>`, not a span: a screen's rules for its own spans (`.gp-why span`, `.hb8-tt span` and about 180 more) never reach it, and the term reads as part of its sentence (`screens/help.js`, `hpScan`). Before 2026-12-11 it was a span, and a play-by-play's calls and why put each first term on a line of its own.
- What does CI run? The UI job's "Every class has one owner" step: the check's own tests (`.github/scripts/test_one_owner.py`), then the check on the tree, which names the file, the line and why for each find.
- Why (2026-12-11)? Home's crowd bar and a coach's read bars on his Ratings tab were both `hr-bar`, and Home's 4-pixel bar blanked the reads (PR 1053 renamed the crowd bar). About 30 more names were shared: game day's `gd-` and Ground's, the game pages' `gp-` and Ground's people pages', the depth view's `dv-` and the Development tab's, the hero's `hr-` and hiring's, short words like `tk`, `gl`, `dr`, `mn`, `yr` and `set`. Ground became `grd-`, Ground's people pages `gpe-`, the depth view `dvw-`, hiring `hrg-`, Trends `tnd-`, the portal's opening day `pdy-`, the faces import `fce-`, the squad's class filter `sb-cf-` and Settings' sandbox `sbx-`. Where a clash had broken a part (Ground's side panel, the Development tab's strip, the new career's road guide, the game page's line under the score, the teams-like-us track), the part has its own look again; every other look a clash gave was kept and written into the screen's own rules (`GAPS.md`, "Some looks came from the old shared names and are kept"). Each, before and after, is in the PR.

## What it reads and what it doesn't

- Only the style files' selectors. It doesn't read the scripts: a script that writes another screen's class into its own markup, to borrow its look, still gets that screen's rules.
- Class and id names only. A rule on a tag or an attribute alone (`kbd`, `[data-drag]`) styles no class of its own, so it reaches every screen: it lives in a shared file, or carries the comment.
- A rule on a tag inside a screen's own class (`.gp-why span`) is that screen's: the check takes the tag for the screen's own markup. Only help's term marks are written into other screens' markup, and they are their own element for that reason.

## Where the knobs are

- `.github/scripts/one_owner.py`: `OWNERS`, each file's prefixes and root words; `SHARED`, the three shared files; `PARTS`, Showtime's prefix.

## Related pages

- [empty-places.md](empty-places.md)
- [sidebar.md](sidebar.md)
