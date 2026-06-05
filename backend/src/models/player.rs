use serde::{Deserialize, Serialize};
use super::position::Position;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub search_name: String,
    pub club_id: u32,
    pub main_position: Position,
    pub side_positions: Vec<Position>,
    pub rating: u8,
}