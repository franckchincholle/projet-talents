// backend/src/scraper.rs

use backend::models::club::Club;
use backend::models::player::Player;
use backend::models::position::Position;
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
    println!(
        "\n[INFO] {} clubs ont été modélisés avec succès.",
        clubs.len()
    );

    // 3. Test unitaire sur le premier club pour valider les sélecteurs de joueurs
    if let Some(first_club) = clubs.first() {
        println!(
            "\n--- TEST DU SCRAPER DE JOUEURS SUR : {} (ID: {}) ---",
            first_club.name, first_club.id
        );
        match scrape_squad(first_club).await {
            Ok(players) => {
                println!(
                    "\n[SUCCÈS] {} joueurs trouvés et convertis pour le club {}.",
                    players.len(),
                    first_club.name
                );
            }
            Err(e) => println!("[ERREUR] Impossible de scraper l'effectif : {}", e),
        }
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

// Fonction pour scraper l'effectif complet d'un club donné
async fn scrape_squad(club: &Club) -> Result<Vec<Player>, Box<dyn Error>> {
    let url = format!(
        "https://www.transfermarkt.fr/squad/startseite/verein/{}",
        club.id
    );
    println!("Lien d'effectif ciblé : {}", url);

    let html = fetch_page(&url).await?;
    let document = Html::parse_document(&html);

    let row_selector = Selector::parse("table.items > tbody > tr").unwrap();

    let name_selector = Selector::parse(".inline-table td.hauptlink a").unwrap();
    let pos_selector = Selector::parse(".inline-table tr:nth-child(2) td").unwrap();

    let mut players = Vec::new();
    let mut player_id_counter = 1;

    for row in document.select(&row_selector) {
        if let (Some(name_elem), Some(pos_elem)) = (
            row.select(&name_selector).next(),
            row.select(&pos_selector).next(),
        ) {
            let name_trimmed = name_elem
                .text()
                .collect::<Vec<_>>()
                .join("")
                .trim()
                .to_string();
            let raw_position = pos_elem.text().collect::<Vec<_>>().join("");

            if !name_trimmed.is_empty() {
                let position_enum = map_text_to_position(&raw_position);

                let search_name = name_trimmed
                    .to_lowercase()
                    .replace('é', "e")
                    .replace('è', "e")
                    .replace('ê', "e")
                    .replace('à', "a")
                    .replace('ç', "c")
                    .replace('ï', "i");

                println!(
                    "   -> [JOUEUR] {} | Poste TM: '{}' -> Traduit: {:?}",
                    name_trimmed,
                    raw_position.trim(),
                    position_enum
                );

                players.push(Player {
                    id: player_id_counter,
                    name: name_trimmed,
                    search_name,
                    club_id: club.id,
                    main_position: position_enum,
                    side_positions: vec![],
                    rating: 0,
                });

                player_id_counter += 1;
            }
        }
    }

    Ok(players)
}

// Convertit le texte brut de Transfermarkt vers notre Enum Position
fn map_text_to_position(text: &str) -> Position {
    match text.trim().to_lowercase().as_str() {
        "gardien de but" | "gardien" => Position::Gardien,
        "défenseur central" => Position::DefenseurCentral,
        "arrière droit" | "arrière lat. droit" => Position::LateralDroit,
        "arrière gauche" | "arrière lat. gauche" => Position::LateralGauche,
        "milieu défensif" => Position::MilieuDefensif,
        "milieu central" | "milieu" => Position::MilieuCentral,
        "milieu offensif" => Position::MilieuOffensif,
        "ailier droit" => Position::AilierDroit,
        "ailier gauche" => Position::AilierGauche,
        "avant-centre" | "buteur" | "deuxième attaquant" => Position::Buteur,
        _ => Position::MilieuCentral,
    }
}
