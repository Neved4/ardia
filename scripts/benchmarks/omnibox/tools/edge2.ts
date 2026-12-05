import * as ref from "/tmp/omnibox-ref-U8/src/omnibox.ts";
import * as neu from "/tmp/ardia-ws.U8Rpup/wt/omnibox/packages/core/src/omnibox.ts";
const cases = ["example.com#\nx", "example.com#x\ny", "example.com#\u2028x", "example.com/#\nx", "example.com?\nx", "example.com?x\n", "example.com?#x", "example.com#?x", "example.com?a#\n"];
for (const c of cases) console.log(JSON.stringify(c).padEnd(22), JSON.stringify(ref.fixupUrl(c)).padEnd(34), JSON.stringify(neu.fixupUrl(c)));
