use crate::map::Map;
/// Structure définissant tous les paramètres pour un niveau donné du donjon.
pub struct LevelConfig {
    // Taille des secteurs
    pub sector_width: usize,
    pub sector_height: usize,

    // Taille de la grille
    pub min_cols: usize,
    pub max_cols: usize,
    pub min_rows: usize,
    pub max_rows: usize,

    // Connexions
    pub extra_count: usize,

    /*
    // Monstres
    pub min_monsters: usize,
    pub max_monsters: usize,
    pub monster_types: Vec<Class>,

    // Objets
    pub min_objects: usize,
    pub max_objects: usize,
    pub object_types: Vec<>,

    // NPCs
    pub max_npcs : usize,
    pub npc_types: Vec<Class>,
    */
}

/// Structure contenant effectivement tous les éléments décrivant un niveau donné du donjon.
pub struct DungeonLevel {
    pub floor: usize,
    pub map: Map,
    // monsters: Vec<Class>,
    // items: Vec<>,
    // npcs: Vec<Class>,
}