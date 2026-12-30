use futures::StreamExt;
use novel_downloader::{download_stream, DownloadEvent};
use std::io::Write;

// usage: cargo run --release --example download -- <provider> <book_id> [output.txt]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        anyhow::bail!("usage: download <provider> <book_id> [output.txt]");
    }
    let (provider, book_id) = (&args[0], &args[1]);
    let mut out: Option<std::fs::File> = None;
    let mut total = 0;

    let mut stream = Box::pin(download_stream(provider.clone(), book_id.clone()));
    while let Some(ev) = stream.next().await {
        match ev? {
            DownloadEvent::BookInfo {
                title,
                author,
                total: t,
                ..
            } => {
                total = t;
                let path = args
                    .get(2)
                    .cloned()
                    .unwrap_or_else(|| format!("{title}.txt"));
                eprintln!("{title} - {author} ({t} chapters) -> {path}");
                let mut f = std::fs::File::create(&path)?;
                writeln!(f, "{title}\n{author}\n")?;
                out = Some(f);
            }
            DownloadEvent::Chapter {
                index,
                title,
                content,
                ..
            } => {
                let f = out.as_mut().expect("book info arrives first");
                writeln!(f, "{title}\n\n{content}\n")?;
                eprint!("\r{}/{total}", index + 1);
            }
            DownloadEvent::ChapterError {
                index,
                title,
                error,
            } => {
                eprintln!("\nchapter {index} '{title}' failed: {error}");
            }
            DownloadEvent::Done { downloaded, failed } => {
                eprintln!("\ndone: {downloaded} downloaded, {failed} failed");
            }
        }
    }
    Ok(())
}
