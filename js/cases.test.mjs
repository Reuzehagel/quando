// Every line in tests/cases.json reads as its `want` through the wasm build, plus a line JS counts differently.
import { readFileSync } from "node:fs";
import { deepStrictEqual } from "node:assert";
import { load } from "./quando.mjs";

const root = new URL("../", import.meta.url);
const { parse } = await load(readFileSync(new URL("target/wasm32-unknown-unknown/release/quando.wasm", root)));
const file = JSON.parse(readFileSync(new URL("tests/cases.json", root), "utf8"));
// the `after` dates are counted in the process zone, so pin one that keeps the wants true anywhere
process.env.TZ = "UTC";
const now = new Date(file.now);

for (const c of file.cases) deepStrictEqual(parse(c.input, now, c.ignored), c.want, c.input);

const text = "café 🎂 tomorrow";
const [span] = parse(text, now).spans;
deepStrictEqual(text.slice(span.start, span.end), "tomorrow");

// clocks go forward at 02:00 on 28 March 2027 in Amsterdam: 4 hours after 01:00 is 06:00, a day after is 01:00 again
process.env.TZ = "Europe/Amsterdam";
const spring = new Date(2027, 2, 28, 1, 0);
deepStrictEqual(parse("in 4 hours", spring).date, "2027-03-28T06:00");
deepStrictEqual(parse("in 1 day 0 hours", new Date(2027, 2, 27, 1, 0)).date, "2027-03-28T01:00");
deepStrictEqual(parse("in 1 day 1 hour", new Date(2027, 2, 27, 1, 30)).date, "2027-03-28T03:30");
console.log(`${file.cases.length + 4} cases agree`);
