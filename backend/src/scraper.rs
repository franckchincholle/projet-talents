// backend/src/scraper.rs

use reqwest::header::USER_AGENT;
use scraper::{Html, Selector};
use std::collections::HashSet;
use std::error::Error;

const APP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("=== DÉMARRAGE DU SCRAPER LIGUE 1 ===");

    let url = "https://www.transfermarkt.fr/ligue-1/startseite/wettbewerb/FR1";
    
    let html_content = fetch_page(url).await?;
    parse_clubs(&html_content)?;

    Ok(())
}

async fn fetch_page(url: &str) -> Result<String, Box<dyn Error>> {
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .header(USER_AGENT, APP_USER_AGENT)
        .send()
        .await?
        .text()
        .await?;
    
    Ok(response)
}

fn parse_clubs(html: &str) -> Result<(), Box<dyn Error>> {
    let document = Html::parse_document(html);
    let club_selector = Selector::parse(".items td.hauptlink a").unwrap();

    let mut unique_clubs = HashSet::new();

    println!("\nClubs filtrés et normalisés pour la Ligue 1 :");
    
    for element in document.select(&club_selector) {
        let club_name = element.text().collect::<Vec<_>>().join("");
        let club_name_trimmed = club_name.trim();

        if let Some(club_url) = element.value().attr("href") {
            // SÉCURITÉ : On cible uniquement les clubs via le pattern '/verein/'
            if club_url.contains("/verein/") && !club_name_trimmed.is_empty() {
                // Si l'URL capturée est celle du calendrier (spielplan), 
                // on la bascule proprement vers la page d'accueil (startseite)
                let normalized_url = club_url.replace("/spielplan/", "/startseite/");
                
                if unique_clubs.insert(normalized_url.clone()) {
                    println!("- {} (URL : https://www.transfermarkt.fr{})", club_name_trimmed, normalized_url);
                }
            }
        }
    }

    println!("\nNombre total de clubs uniques trouvés : {}", unique_clubs.len());
    Ok(())
}