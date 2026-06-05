use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Position {
    Gardien,
    DefenseurCentral,
    LateralDroit,
    LateralGauche,
    MilieuDefensif,
    MilieuCentral,
    MilieuOffensif,
    AilierDroit,
    AilierGauche,
    Buteur,
}