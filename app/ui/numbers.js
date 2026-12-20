// Numbers and money as text: the screens' one helper, as dates.js is for
// dates (UI lane L6, "one number helper"). Before it, 24 screens wrote a
// number in the computer's own format (`toLocaleString()`), 11 in "en-US"
// and eight kept a money helper of their own, so on a Mac set to a
// European format one screen read "1.250" and the next "1,250", and one
// contract "$450k", the next "$450K" and a third "$0.45M".
//
// One family of forms, the one the game's own text uses:
//
// - A count or a figure: "1,250", "12.5". A comma between thousands and a
//   point before the decimals, whatever the computer's own format.
// - Money, short, on rows, cards and tiles: "$8,500" under $10,000,
//   "$450K", "$12.5M", "$1.25B". A loss "-$1.2M"; with `sign`, a gain
//   "+$1.2M".
// - Money, whole, where every dollar counts (a budget line, an account):
//   "$1,250,000", or with its cents, "$0.12".
// - A crowd of people, short: "8,500", "45K", "1.2M" (followers, fans).
//
// A missing value comes back as "" so each screen keeps its own mark for
// one ("-", "–"). CI fails on a number written another way anywhere else in
// the screens (.github/scripts/one_number_helper.py).
"use strict";

const NUM_FORMS = [];
// "1,250" with `digits` decimals (0 to 3), or "" for anything that isn't a
// number.
function numText(v, digits = 0) {
  if (v == null || v === "") return "";
  const n = Number(v);
  if (!Number.isFinite(n)) return "";
  const d = Math.min(3, Math.max(0, Math.round(digits) || 0));
  NUM_FORMS[d] ??= new Intl.NumberFormat("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
  // Never "-0": a figure that rounds to nothing reads 0.
  const t = NUM_FORMS[d].format(n);
  return /^-0(?:\.0+)?$/.test(t) ? t.slice(1) : t;
}

// A size of 10,000 or more by its step: "450K", "12.5M", "1.25B". It moves
// up a step once the rounded value would read 1,000 (999,600 is "1.0M",
// never "1000K").
const NUM_STEPS = [[1e3, "K", 0], [1e6, "M", 1], [1e9, "B", 2]];
function stepped(a) {
  if (a < 1e4) return numText(Math.round(a));
  for (let i = 0; i < NUM_STEPS.length; i++) {
    const [size, mark, d] = NUM_STEPS[i];
    const t = Number((a / size).toFixed(d));
    if (t < 1000 || i === NUM_STEPS.length - 1) return `${numText(t, d)}${mark}`;
  }
  return "";
}

// Money, short: "$8,500", "$450K", "$12.5M", "$1.25B"; "-$1.2M" for a loss
// and, with `sign`, "+$1.2M" for a gain.
function money(v, { sign = false } = {}) {
  if (v == null || v === "") return "";
  const n = Number(v);
  if (!Number.isFinite(n)) return "";
  const body = stepped(Math.abs(n));
  const s = n < 0 && body !== "0" ? "-" : sign && n > 0 && body !== "0" ? "+" : "";
  return `${s}$${body}`;
}

// Money, every dollar: "$1,250,000"; "-$1,250" for a loss. With `digits`,
// the cents too: the live talks' spend, "$0.12".
function moneyFull(v, digits = 0) {
  if (v == null || v === "") return "";
  const n = Number(v);
  if (!Number.isFinite(n)) return "";
  const body = numText(Math.abs(n), digits);
  return `${n < 0 && /[1-9]/.test(body) ? "-" : ""}$${body}`;
}

// A crowd of people, short: "8,500", "45K", "1.2M".
function countShort(v) {
  if (v == null || v === "") return "";
  const n = Number(v);
  if (!Number.isFinite(n)) return "";
  const body = stepped(Math.abs(n));
  return `${n < 0 && body !== "0" ? "-" : ""}${body}`;
}
