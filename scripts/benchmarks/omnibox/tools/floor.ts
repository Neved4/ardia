function median(xs: number[]) { const s = [...xs].sort((a, b) => a - b); return s[s.length >> 1]!; }
let sink = 0;
function time(name: string, iters: number, fn: () => void) {
  for (let i = 0; i < 3; i++) fn();
  const samples: number[] = [];
  for (let r = 0; r < 7; r++) { const t = performance.now(); for (let i = 0; i < iters; i++) fn(); samples.push((performance.now() - t) / iters); }
  console.log(`${name.padEnd(34)} ${median(samples).toFixed(4)} ms`);
}
time("floor: build text x 5000", 5, () => { for (let i = 0; i < 5000; i++) sink += `React native perf notes ${i}`.length; });
console.log(sink > 0 ? "" : "x");
