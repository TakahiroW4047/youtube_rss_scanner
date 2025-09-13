use reqwest;
use tokio;
use scraper::{Html, Selector};
use std::error::Error;
use std::io;

async fn get_rss_url(url: &str) -> Result<String, Box<dyn Error>> {
    let body = reqwest::get(url).await?.text().await?;
    let document = Html::parse_document(&body);
    let selector = Selector::parse("span[itemid]").unwrap();
    let mut result = document
        .select(&selector)
        .next()
        .unwrap()
        .value()
        .attr("itemid")
        .unwrap()
        .to_string();

    result.replace_range(
        ..String::from("https://www.youtube.com/channel/").len(),
        "https://www.youtube.com/feeds/videos.xml?channel_id=",
    );
    Ok(result)
}

fn main() -> Result<(), Box<dyn Error>> {
    const BASE_URL: &str = "https://youtube.com";
    let mut channel_name = String::new();
    io::stdin()
        .read_line(&mut channel_name)
        .expect("I expected a name");
    channel_name = channel_name.trim().to_string();
    let full_url = format!("{BASE_URL}/{channel_name}");

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    let rss = rt.block_on(get_rss_url(&full_url))?;
    println!("{rss}");
    Ok(())
}

