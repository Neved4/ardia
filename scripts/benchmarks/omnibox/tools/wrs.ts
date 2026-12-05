const root = process.argv[2]!;
const pt = await import(`${root}/src/pageText.ts`);
const N = 300000; const u = "https://react5.dev/docs/5";
let t = performance.now(); let x = 0; for (let i = 0; i < N; i++) x += pt.withRootSlash(u).length; console.log("withRootSlash ns", ((performance.now() - t) / N * 1e6).toFixed(0), x > 0);
const m = new Map<string, number>(); for (let i = 0; i < 5000; i++) m.set(`https://react${i}.dev/docs/${i}/`, i);
t = performance.now(); for (let i = 0; i < N; i++) x += m.get(pt.withRootSlash(u)) ?? 0; console.log("wrs+map.get ns", ((performance.now() - t) / N * 1e6).toFixed(0));
