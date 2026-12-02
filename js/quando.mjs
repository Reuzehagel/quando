// quando from JS: `const { parse } = await load(wasmBytesOrModule)`, then
// `parse("dentist fri 9", new Date())` gives { title, date, list, tags, priority, repeat, spans } as in tests/cases.json:
// `date` is "2026-11-21T11:00", or "2026-11-21" with no time; spans count UTF-16 units, as JS strings do. An amount of
// real time ("in 4h") also comes as `after: { days, minutes }`, and its `date` counts across a daylight-saving change.
export async function load(wasm) {
  const result = await WebAssembly.instantiate(wasm);
  const e = (result.instance ?? result).exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  // `now` is read in its local zone; `ignored` holds span texts the user turned back into plain text.
  function parse(text, now, ignored = []) {
    const input = encoder.encode([text, ...ignored].map((s) => s.replaceAll("\n", " ")).join("\n"));
    const ptr = e.quando_alloc(input.length);
    new Uint8Array(e.memory.buffer, ptr, input.length).set(input);
    const out = e.quando_parse(ptr, input.length, now.getFullYear(), now.getMonth() + 1, now.getDate(), now.getHours(), now.getMinutes());
    const len = new DataView(e.memory.buffer).getUint32(out, true);
    const json = decoder.decode(new Uint8Array(e.memory.buffer, out + 4, len));
    e.quando_free(out, len + 4);
    const p = JSON.parse(json);
    if (p.after) {
      // the wasm counts on a clock with no zone; Date knows `now`'s, so days move the wall clock and minutes real time
      const d = new Date(now);
      d.setDate(d.getDate() + p.after.days);
      d.setTime(d.getTime() + p.after.minutes * 60000);
      const pad = (n) => String(n).padStart(2, "0");
      p.date = `${String(d.getFullYear()).padStart(4, "0")}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
    }
    return p;
  }
  return { parse };
}
