use crate::models::{Card};
use rand::seq::SliceRandom;

fn svg_data_uri(svg: &str) -> String {
    format!("data:image/svg+xml;utf8,{}", svg.replace('#', "%23"))
}

// Hard-coded list of assets that exist in the folder (verified previously)
fn get_all_artboards() -> Vec<String> {
    vec![
        svg_data_uri(include_str!("../assets/Artboard 1.svg")),
        svg_data_uri(include_str!("../assets/Artboard 10.svg")),
        svg_data_uri(include_str!("../assets/Artboard 11.svg")),
        svg_data_uri(include_str!("../assets/Artboard 12.svg")),
        svg_data_uri(include_str!("../assets/Artboard 13.svg")),
        svg_data_uri(include_str!("../assets/Artboard 14.svg")),
        svg_data_uri(include_str!("../assets/Artboard 15.svg")),
        svg_data_uri(include_str!("../assets/Artboard 16.svg")),
        svg_data_uri(include_str!("../assets/Artboard 17.svg")),
        svg_data_uri(include_str!("../assets/Artboard 18.svg")),
        svg_data_uri(include_str!("../assets/Artboard 19.svg")),
        svg_data_uri(include_str!("../assets/Artboard 20.svg")),
        svg_data_uri(include_str!("../assets/Artboard 21.svg")),
        svg_data_uri(include_str!("../assets/Artboard 22.svg")),
        svg_data_uri(include_str!("../assets/Artboard 23.svg")),
        svg_data_uri(include_str!("../assets/Artboard 24.svg")),
        svg_data_uri(include_str!("../assets/Artboard 25.svg")),
        svg_data_uri(include_str!("../assets/Artboard 26.svg")),
        svg_data_uri(include_str!("../assets/Artboard 27.svg")),
        svg_data_uri(include_str!("../assets/Artboard 28.svg")),
        svg_data_uri(include_str!("../assets/Artboard 29.svg")),
        svg_data_uri(include_str!("../assets/Artboard 30.svg")),
        svg_data_uri(include_str!("../assets/Artboard 31.svg")),
        svg_data_uri(include_str!("../assets/Artboard 32.svg")),
        svg_data_uri(include_str!("../assets/Artboard 33.svg")),
        svg_data_uri(include_str!("../assets/Artboard 34.svg")),
        svg_data_uri(include_str!("../assets/Artboard 35.svg")),
        svg_data_uri(include_str!("../assets/Artboard 36.svg")),
        svg_data_uri(include_str!("../assets/Artboard 37.svg")),
        svg_data_uri(include_str!("../assets/Artboard 38.svg")),
        svg_data_uri(include_str!("../assets/Artboard 39.svg")),
        svg_data_uri(include_str!("../assets/Artboard 40.svg")),
        svg_data_uri(include_str!("../assets/Artboard 41.svg")),
        svg_data_uri(include_str!("../assets/Artboard 42.svg")),
        svg_data_uri(include_str!("../assets/Artboard 43.svg")),
        svg_data_uri(include_str!("../assets/Artboard 44.svg")),
    ]
}

pub fn shuffle_cards_logic() -> Vec<Card> {
    let mut artboards = get_all_artboards();
    let mut rng = rand::thread_rng();
    artboards.shuffle(&mut rng);
    
    // Take 6 pairs (12 cards total for 4x3 grid)
    let selected = &artboards[0..10];
    let mut cards = Vec::new();
    let mut id = 0;
    for path in selected {
        for _ in 0..2 {
            cards.push(Card {
                id,
                image_path: path.clone(),
                is_flipped: false,
                is_matched: false,
            });
            id += 1;
        }
    }
    cards.shuffle(&mut rng);
    cards
}

// Server-only functions - only compiled when "server" feature is enabled
#[cfg(feature = "server")]
mod server_api {
    use super::*;
    use dioxus::prelude::*;

    #[server]
    pub async fn get_high_scores() -> Result<Vec<HighScore>, ServerFnError> {
        use crate::server::get_data;
        let data = get_data().lock().map_err(|e| ServerFnError::new(format!("Mutex lock error: {}", e)))?;
        let mut scores = data.clone();
        scores.sort_by(|a, b| b.score.cmp(&a.score));
        Ok(scores.into_iter().take(10).collect())
    }

    #[server]
    pub async fn submit_score(player_name: String, score: i32, time_seconds: i32) -> Result<(), ServerFnError> {
        use crate::server::get_data;
        let mut data = get_data().lock().map_err(|e| ServerFnError::new(format!("Mutex lock error: {}", e)))?;
        let next_id = data.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        data.push(HighScore {
            id: next_id,
            player_name,
            score,
            time_seconds,
        });
        Ok(())
    }

    #[server]
    pub async fn get_shuffled_cards() -> Result<Vec<Card>, ServerFnError> {
        Ok(shuffle_cards_logic())
    }
}

// Re-export server functions when server feature is enabled
#[cfg(feature = "server")]
pub use server_api::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shuffle_cards_length() {
        let cards = shuffle_cards_logic();
        assert_eq!(cards.len(), 12, "Should have 12 cards for a 4x3 grid");
    }

    #[test]
    fn test_shuffle_cards_pairs() {
        let cards = shuffle_cards_logic();
        for card in &cards {
            let matches = cards.iter().filter(|c| c.image_path == card.image_path).count();
            assert_eq!(matches, 2, "Each card image should appear exactly twice (as a pair)");
        }
    }

    #[test]
    fn test_shuffle_cards_randomness() {
        let cards1 = shuffle_cards_logic();
        let cards2 = shuffle_cards_logic();
        // It is statistically possible but highly unlikely for two shuffles to be identical
        let paths1: Vec<_> = cards1.iter().map(|c| &c.image_path).collect();
        let paths2: Vec<_> = cards2.iter().map(|c| &c.image_path).collect();
        assert_ne!(paths1, paths2, "Shuffles should be random");
    }

    #[test]
    fn test_assets_exist_on_disk() {
        // This test ensures that the paths we use (whether through asset! or raw strings)
        // actually point to files that exist in the assets directory.
        let cards = shuffle_cards_logic();
        for card in cards {
            // asset! macro in Dioxus 0.7 might return a URL-like string in some modes,
            // but in dev/test it usually contains the path or we can at least check the source.
            // Since we know they are in the 'assets' folder:
            let filename = card.image_path.split('/').last().unwrap();
            let path = std::path::Path::new("assets").join(filename);
            assert!(path.exists(), "Asset file should exist at {:?}", path);
        }
    }

    #[test]
    fn test_dioxus_toml_config() {
        let toml_str = std::fs::read_to_string("Dioxus.toml").expect("Dioxus.toml missing");
        assert!(toml_str.contains("asset_dir = \"assets\""), "Dioxus.toml should specify 'assets' as the asset directory");
    }

    #[test]
    fn test_main_rs_config_sanity() {
        let main_content = std::fs::read_to_string("src/main.rs").expect("src/main.rs missing");
        
        // We found that manually setting with_resource_directory(current_dir) broke asset loading
        // in Dioxus 0.7 Desktop. The default Config handles it better when using asset! macro.
        assert!(
            !main_content.contains(".with_resource_directory("),
            "src/main.rs should NOT use .with_resource_directory() as it was found to cause 404s in Desktop mode"
        );
        
        assert!(
            main_content.contains("Config::new()"),
            "src/main.rs should use Config::new() for Desktop launch"
        );
    }

    #[tokio::test]
    #[cfg(feature = "server")]
    async fn test_submit_and_get_scores() {
        // Ensure DB is init
        crate::server::init_db().await;
        
        // Clear or just add
        submit_score("Tester".to_string(), 9999, 10).await.unwrap();
        
        let scores = get_high_scores().await.unwrap();
        assert!(scores.iter().any(|s| s.player_name == "Tester" && s.score == 9999));
    }

    #[tokio::test]
    #[cfg(feature = "server")]
    async fn test_get_shuffled_cards_rpc() {
        let result = get_shuffled_cards().await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 12);
    }
}