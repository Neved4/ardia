import * as ref from "/tmp/omnibox-ref-U8/src/omnibox.ts";
const cases = ["example12.com/path?q=12","https://x.com/a","localhost:3000","192.168.1.1/admin","printer.local","[::1]:8080","en.wikipedia.org/wiki/Jim Beam","github.com/search?q=a b","/Users/me/My File.html","bücher.de","mailto:a@b.c","react native 12","xn--bcher-kva.example","a.b/c#d","a.b#\u2028x","a.b?\n","a.b:80","a.b:99999","javascript:1/a b"];
for (const c of cases) console.log(JSON.stringify(c).padEnd(34), JSON.stringify(ref.fixupUrl(c)));
