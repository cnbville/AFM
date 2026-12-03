// Dates and hours as text: the screens' one helper (sanity check seed 402,
// O1). It writes the same family of forms as the engine's own helper,
// `calendar/text.rs` (docs/reference/how-it-works/dates.md), in the form
// the first playable's design uses ("Wed 4 Mar"):
//
// - The day comes before the month: "Wed 4 Mar", "4 March".
// - Short names on a screen's rows and cards ("Wed 4 Mar", "4 Mar",
//   "Mar 2026"); whole names in what people say and in a page's title
//   ("4 March", "March 2026").
// - The year only where it matters: each form comes without it and with
//   it, and `shortTextFrom` adds it only outside today's year.
// - One hour form: "7 PM" on the hour, "7:30 PM" off it.
//
// The game sends most dates as text already. A date a screen works with
// (a chart, a week, a day to pick) comes as ISO data, "2026-03-04", and only
// this file turns it into text or counts days with it. So no screen keeps
// month names, a clock or the browser's own date words: those wrote
// "Saturday, September 5" beside the game's "Sat 5 Sep", and "Invalid Date"
// when a screen was handed text. CI fails on a date written anywhere else
// in the screens (.github/scripts/one_date_helper.py).
"use strict";

const MONTH_NAMES = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
// In the order the browser counts them: 0 is Sunday.
const WEEKDAY_NAMES = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const DAY_MS = 864e5;

// "2026-03-04" as its parts (`n` counts days from 1 January 1970), or null
// for anything that isn't a real ISO day.
function isoParts(iso) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(iso ?? ""));
  if (!m) return null;
  const y = Number(m[1]), mo = Number(m[2]), d = Number(m[3]);
  const t = new Date(Date.UTC(y, mo - 1, d));
  t.setUTCFullYear(y);
  if (t.getUTCMonth() !== mo - 1 || t.getUTCDate() !== d) return null;
  return { y, m: mo, d, wd: t.getUTCDay(), n: Math.round(t.getTime() / DAY_MS) };
}
// A form of an ISO day. A screen handed anything else shows what it got
// and says so in the console, never "Invalid Date": the game's side is the
// one to fix (it sends ISO for data, `calendar::iso`).
function dateIn(iso, form) {
  const p = isoParts(iso);
  if (p) return form(p);
  if (iso == null || iso === "") return "";
  console.error(`A screen was handed ${JSON.stringify(iso)} where the game sends an ISO day (YYYY-MM-DD).`);
  return String(iso);
}

// "March" and "Mar" for month 3 (1 to 12).
const monthName = (m) => MONTH_NAMES[Math.min(12, Math.max(1, Math.round(Number(m) || 1))) - 1];
const monthShort = (m) => monthName(m).slice(0, 3);
// "Wednesday" and "Wed".
const weekdayName = (iso) => dateIn(iso, (p) => WEEKDAY_NAMES[p.wd]);
const weekdayShort = (iso) => dateIn(iso, (p) => WEEKDAY_NAMES[p.wd].slice(0, 3));

// "Mon" to "Sun": a week's columns, Monday first as the game's weeks run.
const weekHeads = () => [1, 2, 3, 4, 5, 6, 0].map((k) => WEEKDAY_NAMES[k].slice(0, 3));

// "Wed 4 Mar": a day on a screen (the top bar's form).
const dayText = (iso) => dateIn(iso, (p) => `${WEEKDAY_NAMES[p.wd].slice(0, 3)} ${p.d} ${monthShort(p.m)}`);
// "Wed 4 Mar 2026": a day with its year, a page's head.
const dateText = (iso) => dateIn(iso, (p) => `${WEEKDAY_NAMES[p.wd].slice(0, 3)} ${p.d} ${monthShort(p.m)} ${p.y}`);
// "4 Mar": a day in a row, on a chart or in a short line.
const shortText = (iso) => dateIn(iso, (p) => `${p.d} ${monthShort(p.m)}`);
// "4 Mar 2026".
const shortTextYear = (iso) => dateIn(iso, (p) => `${p.d} ${monthShort(p.m)} ${p.y}`);
// "4 Mar" in today's year, "4 Mar 2025" outside it.
function shortTextFrom(iso, today) {
  const a = isoParts(iso), b = isoParts(today);
  return a && b && a.y === b.y ? shortText(iso) : shortTextYear(iso);
}
// "Mar 2026": a month on a screen.
const monthText = (iso) => dateIn(iso, (p) => `${monthShort(p.m)} ${p.y}`);
// "4 March": a day as people say it.
const dateWords = (iso) => dateIn(iso, (p) => `${p.d} ${monthName(p.m)}`);
// "4 March 2026".
const dateWordsYear = (iso) => dateIn(iso, (p) => `${p.d} ${monthName(p.m)} ${p.y}`);
// "March 2026": a month in words, or a page's title.
const monthWords = (iso) => dateIn(iso, (p) => `${monthName(p.m)} ${p.y}`);
// When a day was or will be, said today: "today", "yesterday", "tomorrow",
// "on Saturday" inside a week either way, "last week", then "on 3 March".
function whenWords(iso, today) {
  const a = isoParts(iso), b = isoParts(today);
  if (!a || !b) return dateWords(iso);
  const back = b.n - a.n;
  if (back === 0) return "today";
  if (back === 1) return "yesterday";
  if (back === -1) return "tomorrow";
  if (Math.abs(back) >= 2 && Math.abs(back) <= 6) return `on ${WEEKDAY_NAMES[a.wd]}`;
  if (back >= 7 && back <= 13) return "last week";
  return `on ${dateWords(iso)}`;
}

// "4 PM" on the hour and "4:30 PM" off it, for a minute after midnight on
// your local clock: the one hour form, so "5 AM to 7 AM" reads alike.
function clockText(minute) {
  const t = ((Math.round(Number(minute) || 0) % 1440) + 1440) % 1440;
  const h = Math.floor(t / 60), mi = t % 60;
  const h12 = h % 12 === 0 ? 12 : h % 12, ap = h < 12 ? "AM" : "PM";
  return mi ? `${h12}:${String(mi).padStart(2, "0")} ${ap}` : `${h12} ${ap}`;
}

// Counting days with ISO data.
const isoOf = (y, m, d) => `${String(y).padStart(4, "0")}-${String(m).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
// Day `n` (days from 1 January 1970) as ISO.
function isoOfDay(n) {
  const t = new Date(Math.round(n) * DAY_MS);
  return isoOf(t.getUTCFullYear(), t.getUTCMonth() + 1, t.getUTCDate());
}
const dayNumber = (iso) => { const p = isoParts(iso); return p ? p.n : NaN; };
// The ISO day `k` days after (or before) another.
const isoAdd = (iso, k) => { const p = isoParts(iso); return p ? isoOfDay(p.n + k) : iso; };
// Days from one ISO day to another: 7 from a Monday to the next.
const isoDays = (from, to) => dayNumber(to) - dayNumber(from);
// The first of each month after day `n0` and before day `n1`, as ISO: a
// chart's month ticks.
function monthStarts(n0, n1) {
  const out = [];
  const p = isoParts(isoOfDay(Math.floor(n0)));
  if (!p) return out;
  let y = p.y, m = p.m;
  for (;;) {
    m += 1;
    if (m > 12) { m = 1; y += 1; }
    const iso = isoOf(y, m, 1);
    if (dayNumber(iso) >= n1) return out;
    out.push(iso);
  }
}

// The computer's own clock, for what happens outside the game: a file
// saved, an autosave, a version published. The same forms, on the time
// this computer keeps.
const isoOfTime = (t) => { const d = new Date(t); return isoOf(d.getFullYear(), d.getMonth() + 1, d.getDate()); };
const clockOfTime = (t) => { const d = new Date(t); return clockText(d.getHours() * 60 + d.getMinutes()); };
// When a file was saved, from its seconds: "Today, 11:42 AM",
// "Yesterday, 4:05 PM", "19 Oct, 4:05 PM", "19 Oct 2025, 4:05 PM".
function savedText(secs) {
  if (!secs) return "";
  const t = secs * 1000, day = isoOfTime(t), today = isoOfTime(Date.now());
  const back = isoDays(day, today);
  const when = back === 0 ? "Today" : back === 1 ? "Yesterday" : shortTextFrom(day, today);
  return `${when}, ${clockOfTime(t)}`;
}
// A stamp's day: "2026-10-21 14:03 UTC" (a world file) or
// "2026-10-21T14:03:00Z" (a published version) -> "21 Oct 2026".
const builtText = (stamp) => (isoParts(String(stamp || "").slice(0, 10)) ? shortTextYear(String(stamp).slice(0, 10)) : "");
