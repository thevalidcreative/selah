// Checks the built site: every internal link, heading link and picture must
// exist, every article must be in the menu, and nothing may be left unfinished.
import { existsSync, globSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const dist = ".vitepress/dist";
const problems = [];
const pages = new Map();
for (const file of globSync(`${dist}/**/*.html`)) {
  const url = `/${relative(dist, file).replace(/index\.html$/, "").replace(/\.html$/, "")}`;
  pages.set(url, readFileSync(file, "utf8"));
}

let links = 0;
for (const [url, html] of pages) {
  const ids = (page) =>
    new Set([...page.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));
  for (const [, raw] of html.matchAll(/\s(?:href|src)="([^"]+)"/g)) {
    const link = raw.replaceAll("&amp;", "&");
    if (/^(https?:|mailto:|data:)/.test(link)) continue;
    links += 1;
    const [path, hash] = link.split("#");
    const target = path || url;
    const page = pages.get(target);
    const file = join(dist, decodeURIComponent(target));
    if (page === undefined && !(existsSync(file) && statSync(file).isFile())) {
      problems.push(`${url}: ${link} leads nowhere`);
    } else if (hash && page && !ids(page).has(decodeURIComponent(hash))) {
      problems.push(`${url}: ${link} has no such heading`);
    }
  }
  if (/lorem ipsum|\bTODO\b|\bTBD\b|coming soon/i.test(html)) {
    problems.push(`${url}: something is unfinished`);
  }
}

const menu = pages.get("/faq");
for (const url of pages.keys()) {
  if (["/", "/404"].includes(url)) continue;
  if (!menu.includes(`href="${url}"`)) problems.push(`${url} is not in the menu`);
}

console.log(`${pages.size} pages, ${links} links and pictures checked`);
if (problems.length) {
  console.error([...new Set(problems)].join("\n"));
  process.exit(1);
}
