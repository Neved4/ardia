const root = process.argv[2];
const F = await import(`${root}/src/fuzzy.ts`);
const R = await import(`${root}/src/fuzzy.reference.ts`);
let seed = 7; const rnd = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed / 0x7fffffff; };
const alpha = "abcxyz019 ./-_ÉéΩ";
const word = () => Array.from({ length: 1 + Math.floor(rnd() * 6) }, () => alpha[Math.floor(rnd() * alpha.length)]).join("");
let bad = 0, n = 0;
for (let i = 0; i < 20000; i++) {
  const q = word(), t = word() + " " + word();
  n++; if (F.fuzzyScore(q, t) !== R.fuzzyScore(q, t)) bad++;
}
for (let i = 0; i < 3000; i++) {
  const q = word();
  const acts = Array.from({ length: 1 + Math.floor(rnd() * 30) }, (_, k) => ({ id: "a" + k, title: word() + " " + word(), keywords: [word()] }));
  const limit = 1 + Math.floor(rnd() * 5);
  n++;
  if (JSON.stringify(F.matchActions(q, acts, limit)) !== JSON.stringify(R.matchActions(q, acts, limit))) bad++;
}
console.log(`cases=${n} mismatches=${bad}`);
