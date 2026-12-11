use scraper::{Html, Selector};

fn main() {
    if let Err(e) = hn_headlines("https://news.ycombinator.com") {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}

fn hn_headlines(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("skr4p3/0.1")
        .build()?;
    let body = client.get(url).send()?.error_for_status()?.text()?;

    let doc = Html::parse_document(&body);
    // Hacker News marks each headline link with <span class="titleline"><a>
    let stories = Selector::parse(".titleline > a").unwrap();

    for (n, story) in doc.select(&stories).enumerate() {
        let title: String = story.text().collect();
        println!("{:>2}. {}", n + 1, title);
    }
    Ok(())
}
