# usage: python3 -I scripts/twkan_dl.py <book_id> [out_dir]
import html, os, re, subprocess, sys, time
from html.parser import HTMLParser

UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
book = sys.argv[1]
out_dir = os.path.expanduser(sys.argv[2] if len(sys.argv) > 2 else "~/Downloads")
cache_dir = os.path.expanduser(f"~/.cache/twkan_dl/{book}")
os.makedirs(cache_dir, exist_ok=True)
ref = f"https://twkan.com/book/{book}/index.html"


def get(url, referer):
    for attempt in range(6):
        r = subprocess.run(["curl", "-s", "-m", "30", "-A", UA, "-e", referer, url], capture_output=True)
        text = r.stdout.decode("utf-8", "replace")
        if r.returncode == 0 and "Just a moment" not in text[:2000]:
            return text
        time.sleep(60 * (attempt + 1))
    raise RuntimeError(f"failed: {url}")


class Content(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.depth, self.parts, self.title, self.in_h1 = 0, [], "", False

    def handle_starttag(self, tag, attrs):
        if self.depth:
            if tag == "div":
                self.depth += 1
            elif tag in ("br", "p"):
                self.parts.append("\n")
        elif tag == "div" and dict(attrs).get("id") == "txtcontent0":
            self.depth = 1
        if tag == "h1":
            self.in_h1 = True

    def handle_endtag(self, tag):
        if self.depth and tag == "div":
            self.depth -= 1
        if tag == "h1":
            self.in_h1 = False

    def handle_data(self, d):
        if self.depth:
            self.parts.append(d)
        elif self.in_h1 and not self.title:
            self.title = d.strip()


info = get(f"https://twkan.com/book/{book}.html", "https://twkan.com/")
name = html.unescape(re.search(r"<h1><a[^>]*>([^<]+)</a></h1>", info).group(1)).strip()
author = re.search(r'og:novel:author" content="([^"]*)"', info)
cat = get(f"https://twkan.com/ajax_novels/chapterlist/{book}.html", ref)
chapters = re.findall(r'href="(https://twkan\.com/txt/\d+/\d+)"[^>]*>([^<]+)</a>', cat)
if not chapters:
    sys.exit("no chapters found")
print(f"{name}: {len(chapters)} chapters", flush=True)

junk = re.compile(r"首發|首发|小說網|小説網|twkan|𝕥𝕨𝕜𝕒𝕟", re.I)
out = os.path.join(out_dir, re.sub(r'[\\/:*?"<>|]', "_", name) + ".txt")
with open(out, "w", encoding="utf-8") as f:
    f.write(f"{name}\n作者：{author.group(1) if author else ''}\n\n")
    for i, (url, title) in enumerate(chapters, 1):
        cache = os.path.join(cache_dir, url.rsplit("/", 1)[1] + ".html")
        try:
            page = open(cache, encoding="utf-8").read()
        except FileNotFoundError:
            page = get(url, ref)
            open(cache, "w", encoding="utf-8").write(page)
            time.sleep(1.5)
        p = Content()
        p.feed(page)
        head = p.title or title.strip()
        lines = [l.strip().replace(" ", "") for l in "".join(p.parts).splitlines()]
        lines = [l for l in lines if l and not junk.search(l)]
        if lines and lines[0] == head:
            lines = lines[1:]
        f.write(f"{head}\n\n" + "\n\n".join(lines) + "\n\n\n")
        print(f"\r{i}/{len(chapters)}", end="", flush=True)
print(f"\nsaved: {out}")
