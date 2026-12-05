import * as ref from "/tmp/omnibox-ref-U8/src/omnibox.ts";
import * as neu from "/tmp/ardia-ws.U8Rpup/wt/omnibox/packages/core/src/omnibox.ts";
const cases = ["a.b#\nx", "a.b#\u2028x", "a.b#x\ny", "a.b?\u2028", "a.b?#", "a.b?x#\ny", "a.b:12345", "a.b:123456", "a.b:1234", "a.b/a\u3000b", "a.b/a\u00a0b", "a.b/a\ufeffb", "a.b/a\u180eb", "a.b/a\u0085b", "a.b/\u2028", "/\u00a0x", "/ x", "/"];
for (const c of cases) console.log(JSON.stringify(c).padEnd(22), JSON.stringify(ref.fixupUrl(c)).padEnd(34), JSON.stringify(neu.fixupUrl(c)));
