#[derive(Debug, Clone, Copy, PartialEq, Eq)]

/// Tuile basique pour la carte. Elle possède des traits qui permettent de faire des copies et des comparaisons.
pub enum Tile {
    Rock,
    HorizontalWall,
    VerticalWall,
    RoomFloor,
    Corridor,
    Door,
    Staircase,
}

pub struct Map {
    width: usize,
    height: usize,
    tiles: Vec<Vec<Tile>>
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self{
        let tiles = vec![vec![Tile::Rock; width]; height]; // On initialise la map à seulement des rocs
        Self {
            width,
            height,
            tiles,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn tiles(&self) -> &[Vec<Tile>] {
        &self.tiles // On souhaite accéder aux données sans les déplacer
    }

    /// Pour récupérer le contenu d'une tuile si elle est dans les bordures de la map (sinon renvoie None)
    pub fn tile_at(&self, x: usize, y: usize) -> Option<Tile> {

        if x < self.width && y < self.height {
            Some(self.tiles[y][x])
        }

        else {
            None
        }
        
    }

    /// Remplace une tuile par un type de tuile donné en (x,y). Renvoie true si la modification a été faite.
    pub fn set_tile(&mut self, x: usize, y: usize, tile: Tile) -> bool {

        if x < self.width && y < self.height {
            self.tiles[y][x] = tile;
            true
        }

        else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_creation() {
        let map = Map::new(10, 6);

        assert_eq!(map.width(), 10);
        assert_eq!(map.height(), 6);
        assert_eq!(map.tile_at(0, 0), Some(Tile::Rock));
        assert_eq!(map.tile_at(15, 20), None);
    }

    #[test]
    fn test_set_tile() {
        let mut map = Map::new(10,6);

        assert!(map.set_tile(2, 3, Tile::RoomFloor));
        assert_eq!(map.tile_at(2, 3), Some(Tile::RoomFloor));
        assert!(!map.set_tile(15, 20, Tile::RoomFloor));
    }
}