import * as ref from "/tmp/omnibox-ref-U8/src/omnibox.ts";
for (const c of ["example.com/a#\nx", "example.com/a#\u2028x", "example.com/a#x\ny", "example.com/a?\nb", "example.com/a?\u2028b"]) console.log(JSON.stringify(c), JSON.stringify(ref.fixupUrl(c)));
