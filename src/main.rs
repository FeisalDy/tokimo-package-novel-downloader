use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dialoguer::{Confirm, FuzzySelect, Input, Select};
use futures::StreamExt;
use novel_downloader::{
    download_stream, get_book_info, list_providers, search_stream, DownloadEvent,
};

#[derive(Parser)]
#[command(version, about = "Multi-site web novel search and download")]
struct Cli {
    /// Run without a subcommand for interactive mode
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List supported sites
    Providers,
    /// Search all sites that support search
    Search {
        query: String,
        /// Only show results from this site
        #[arg(short, long)]
        site: Option<String>,
    },
    /// Show book metadata
    Info { provider: String, book_id: String },
    /// Download a book to a text file
    Download {
        provider: String,
        book_id: String,
        /// Output file (default: <title>.txt)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    // full backtrace on errors unless the user chose otherwise
    if std::env::var_os("RUST_BACKTRACE").is_none() {
        std::env::set_var("RUST_BACKTRACE", "1");
    }
    run()
}

#[tokio::main]
async fn run() -> Result<()> {
    let Some(command) = Cli::parse().command else {
        return interactive().await;
    };
    match command {
        Command::Providers => {
            for p in list_providers() {
                let mark = if p.supports_search { "search" } else { "" };
                println!("{:<16}{:<8}{}", p.name, mark, p.url);
            }
        }
        Command::Search { query, site } => {
            let mut stream = Box::pin(search_stream(query));
            let mut n = 0;
            while let Some(r) = stream.next().await {
                if site.as_deref().is_some_and(|s| s != r.site) {
                    continue;
                }
                n += 1;
                println!(
                    "{}\t{}\t{}\t{}\t{}",
                    r.site, r.book_id, r.title, r.author, r.latest_chapter
                );
            }
            if n == 0 {
                eprintln!("no results");
            }
        }
        Command::Info { provider, book_id } => {
            let b = get_book_info(&provider, &book_id).await?;
            println!("{} - {}", b.book_name, b.author);
            println!(
                "status: {}  updated: {}  words: {}",
                b.serial_status, b.update_time, b.word_count
            );
            let chapters: usize = b.volumes.iter().map(|v| v.chapters.len()).sum();
            println!("chapters: {chapters} in {} volume(s)", b.volumes.len());
            if !b.summary.is_empty() {
                println!("\n{}", b.summary);
            }
        }
        Command::Download {
            provider,
            book_id,
            output,
        } => {
            download(provider, book_id, output).await?;
        }
    }
    Ok(())
}

async fn interactive() -> Result<()> {
    let modes = [
        "Search all sites",
        "Search one site",
        "Download by site and book id",
    ];
    let Some(mode) = Select::new()
        .with_prompt("Mode (Esc to cancel)")
        .items(&modes)
        .default(0)
        .interact_opt()?
    else {
        return Ok(());
    };

    let picked = match mode {
        0 => pick_from_search(None).await?,
        1 => match pick_provider(true)? {
            Some(site) => pick_from_search(Some(site)).await?,
            None => None,
        },
        _ => match pick_provider(false)? {
            Some(site) => {
                let id: String = Input::new().with_prompt("Book id").interact_text()?;
                Some((site, id.trim().to_string()))
            }
            None => None,
        },
    };
    let Some((provider, book_id)) = picked else {
        return Ok(());
    };

    eprintln!("fetching book info...");
    let book = get_book_info(&provider, &book_id).await?;
    let chapters: usize = book.volumes.iter().map(|v| v.chapters.len()).sum();
    if chapters == 0 {
        anyhow::bail!(
            "no chapters found for {provider}/{book_id} (wrong id, or the site blocked the request)"
        );
    }
    println!(
        "{} - {} | {} | {chapters} chapters",
        book.book_name, book.author, book.serial_status
    );

    let output: String = Input::new()
        .with_prompt("Save as")
        .default(format!("{}.txt", sanitize(&book.book_name)))
        .interact_text()?;
    if !Confirm::new()
        .with_prompt("Download?")
        .default(true)
        .interact()?
    {
        return Ok(());
    }
    download(provider, book_id, Some(output.into())).await
}

/// Pick a site by name; `search_only` limits the list to sites with search.
fn pick_provider(search_only: bool) -> Result<Option<String>> {
    let providers: Vec<_> = list_providers()
        .into_iter()
        .filter(|p| !search_only || p.supports_search)
        .collect();
    let labels: Vec<String> = providers
        .iter()
        .map(|p| format!("{:<16}{}", p.name, p.url))
        .collect();
    let pick = FuzzySelect::new()
        .with_prompt("Site (type to filter)")
        .items(&labels)
        .interact_opt()?;
    Ok(pick.map(|i| providers[i].name.clone()))
}

/// Search (optionally one site only) and let the user pick a result.
async fn pick_from_search(site: Option<String>) -> Result<Option<(String, String)>> {
    let query: String = Input::new().with_prompt("Search").interact_text()?;

    eprintln!("searching...");
    let mut results = Vec::new();
    let mut stream = Box::pin(search_stream(query));
    while let Some(r) = stream.next().await {
        if site.as_deref().is_none_or(|s| s == r.site) {
            results.push(r);
        }
    }
    if results.is_empty() {
        anyhow::bail!("no results");
    }

    let labels: Vec<String> = results
        .iter()
        .map(|r| {
            format!(
                "{} - {} [{}] {}",
                r.title, r.author, r.site, r.latest_chapter
            )
        })
        .collect();
    let pick = FuzzySelect::new()
        .with_prompt("Pick a book (type to filter, Esc to cancel)")
        .items(&labels)
        .interact_opt()?;
    Ok(pick.map(|i| (results[i].site.clone(), results[i].book_id.clone())))
}

async fn download(provider: String, book_id: String, output: Option<PathBuf>) -> Result<()> {
    let mut out: Option<std::fs::File> = None;
    let mut total = 0;
    let mut stream = Box::pin(download_stream(provider, book_id));

    while let Some(ev) = stream.next().await {
        match ev? {
            DownloadEvent::BookInfo {
                title,
                author,
                summary,
                total: t,
            } => {
                total = t;
                let path = output
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(format!("{}.txt", sanitize(&title))));
                eprintln!("{title} - {author} ({t} chapters) -> {}", path.display());
                let mut f = std::fs::File::create(&path)
                    .with_context(|| format!("cannot create {}", path.display()))?;
                writeln!(f, "{title}\n{author}\n")?;
                if !summary.is_empty() {
                    writeln!(f, "{summary}\n")?;
                }
                out = Some(f);
            }
            DownloadEvent::Chapter {
                index,
                volume,
                title,
                content,
            } => {
                let f = out.as_mut().context("chapter received before book info")?;
                if let Some(v) = volume {
                    writeln!(f, "\n== {v} ==\n")?;
                }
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

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect()
}
