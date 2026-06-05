use backend::models::club::Club;
use reqwest::header::USER_AGENT;
use scraper::{Html, Selector};
use std::collections::HashSet;
use std::error::Error;

const APP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("=== DÉMARRAGE DU SCRAPER LIGUE 1 ===");

    let url = "https://www.transfermarkt.fr/ligue-1/startseite/wettbewerb/FR1";
    
    // 1. Récupérer le HTML de la page principale
    let html_content = fetch_page(url).await?;
    
    // 2. Extraire la liste des clubs
    let clubs = parse_clubs(&html_content)?;
    println!("\n[INFO] {} clubs ont été modélisés avec succès.", clubs.len());

    // 3. Boucler sur chaque club pour scraper son effectif (Simulé pour le MVP pour l'instant)
    for club in clubs.iter().take(2)
        println!("\n--> Préparation du traitement pour : {} (ID: {})", club.name, club.id);
    }

    Ok(())
}

// Fonction asynchrone pour récupérer le HTML d'une page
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

// Fonction pour parser les clubs et retourner un vecteur de Club
fn parse_clubs(html: &str) -> Result<Vec<Club>, Box<dyn Error>> {
    let document = Html::parse_document(html);
    let club_selector = Selector::parse(".items td.hauptlink a").unwrap();

    let mut unique_urls = HashSet::new();
    let mut clubs = Vec::new();

    for element in document.select(&club_selector) {
        let club_name = element.text().collect::<Vec<_>>().join("");
        let club_name_trimmed = club_name.trim().to_string();

        if let Some(club_url) = element.value().attr("href") {
            if club_url.contains("/verein/") && !club_name_trimmed.is_empty() {
                let normalized_url = club_url.replace("/spielplan/", "/startseite/");
                
                if unique_urls.insert(normalized_url.clone()) {
                    if let Some(club_id) = extract_club_id(&normalized_url) {
                        clubs.push(Club {
                            id: club_id,
                            name: club_name_trimmed,
                            logo_url: None,
                        });
                    }
                }
            }
        }
    }

    Ok(clubs)
}

// Fonction utilitaire pour extraire l'ID numérique de l'URL d'un club
fn extract_club_id(url: &str) -> Option<u32> {
    if let Some(index) = url.find("verein/") {
        let sub_str = &url[index + 7..];
        let id_str: String = sub_str.chars().take_while(|c| c.is_ascii_digit()).collect();
        return id_str.parse::<u32>().ok();
    }
    None
}