# Novel Downloader (Rust)

A command-line web novel downloader: search for and download web novels from 83 supported sites.

A Rust rewrite of [saudadez21/novel-downloader](https://github.com/saudadez21/novel-downloader).

## Features

- 🔍 Search novels across multiple sites (42 sites support search)
- 📥 Download novels and save them as TXT files
- 📊 Download progress bar
- 🌐 Supports 83 novel sites
- 🔤 Automatic encoding detection (UTF-8, GBK, Big5, EUC-JP, etc.)

## Installation

```bash
# clone the project
git clone <repo-url>
cd novel-downloader-rs

# build
cargo build --release

# the executable is at target/release/novel-downloader
```

## Usage

### Interactive mode (default)

```bash
./novel-downloader
# enter a novel title, pick a search result, and it downloads automatically
```

### Search mode

```bash
./novel-downloader search 斗罗大陆
```

### Direct download

```bash
./novel-downloader download <provider> <book_id> [output.txt]
```

### List supported sites

```bash
./novel-downloader list
```

## Supported Sites (83)

### Search Supported (42)

| Site | URL |
|------|-----|
| biquge5 | biquge5.com |
| biquguo | biquguo.com |
| bxwx9 | bxwx9.org |
| ciluke | ciluke.com |
| fsshu | fsshu.com |
| ktshu | ktshu.cc |
| n37yue | 37yue.com |
| mangg_net | mangg.net |
| n23ddw | 23ddw.net |
| alicesw | alicesw.com |
| b520 | b520.cc |
| biquge345 | biquge345.com |
| bixiange | bixiange.me |
| ciyuanji | ciyuanji.com |
| czbooks | czbooks.net |
| dxmwx | dxmwx.org |
| esjzone | esjzone.cc |
| haiwaishubao | haiwaishubao.com |
| hetushu | hetushu.com |
| i25zw | i25zw.com |
| ixdzs8 | ixdzs8.com |
| jpxs123 | jpxs123.com |
| laoyaoxs | laoyaoxs.org |
| n101kanshu | 101kanshu.com |
| n23qb | 23qb.com |
| n37yq | 37yq.com |
| n71ge | 71ge.com |
| piaotia | piaotia.com |
| qbtr | qbtr.cc |
| quanben5 | quanben5.com |
| shuhaige | shuhaige.net |
| tongrenquan | tongrenquan.org |
| tongrenshe | tongrenshe.cc |
| trxs | trxs.cc |
| ttkan | ttkan.co |
| uaa | uaa.com |
| xiguashuwu | xiguashuwu.com |
| yodu | yodu.org |
| kadokado | kadokado.com.tw |
| n8novel | 8novel.com |
| linovel | linovel.net |
| qidian | qidian.com |

### Download Only (41)

| Site | URL |
|------|-----|
| blqudu | blqudu.cc |
| lewenn | lewenn.net |
| n69hao | 69hao.com |
| mjyhb | mjyhb.com |
| shauthor | shauthor.com |
| xshbook | xshbook.com |
| linovelib | linovelib.com |
| wenku8 | wenku8.net |
| sfacg | sfacg.com |
| ciweimao | ciweimao.com |
| fanqienovel | fanqienovel.com |
| akatsuki_novels | akatsuki-novels.com |
| alphapolis | alphapolis.co.jp |
| dushu | dushu.com |
| faloo | faloo.com |
| guidaye | guidaye.com |
| hongxiuzhao | hongxiuzhao.net |
| kunnu | kunnu.com |
| lnovel | lnovel.org |
| lvsewx | lvsewx.cc |
| mangg_com | mangg.com |
| novelpia | novelpia.com |
| pilibook | pilibook.net |
| ruochu | ruochu.com |
| shaoniandream | shaoniandream.com |
| shencou | shencou.com |
| shu111 | shu111.com |
| syosetu | syosetu.com |
| syosetu18 | novel18.syosetu.com |
| syosetu_org | syosetu.org |
| tianyabooks | tianyabooks.com |
| twkan | twkan.com |
| westnovel | westnovel.com |
| westnovel_sub | westnovel.com |
| wxsck | wxsck.com |
| yamibo | yamibo.com |
| yibige | yibige.com |
| zhenhunxiaoshuo | zhenhunxiaoshuo.com |
| n17k | 17k.com |
| n69shuba | 69shuba.com |
| qqbook | qqbook.com |

## Example

Search for and download *Douluo Dalu* (斗罗大陆):

```bash
$ ./novel-downloader search 斗罗大陆
Searching '斗罗大陆' across 42 providers...

  ✓ hetushu (5 results)
  ✓ dxmwx (5 results)
  ✓ i25zw (5 results)
  ...

Found 67 results:

[ 1] 斗罗大陆 - 唐家三少 [dxmwx]
[ 2] 斗罗大陆 - 唐家三少 [hetushu]
...

Select a novel to download: 1

Downloading...
⠋ [00:05:32] [################>-----------------------] 226/686 (12m)

Saved to: 斗罗大陆.txt (686 chapters downloaded, 0 failed)
```

## Tech Stack

- **Language**: Rust
- **HTTP**: reqwest (cookies, gzip, brotli)
- **HTML parsing**: scraper (CSS selectors)
- **Async runtime**: tokio
- **CLI**: dialoguer + indicatif
- **Encoding**: encoding_rs (GBK/Big5/EUC-JP, etc.)

## Notes

- Some sites may require a VPN/proxy to access
- Download speed is limited by each site; requests are spaced 100 ms apart per chapter to avoid being blocked
- VIP/paid chapters cannot be downloaded
- Some sites may be offline or have changed
