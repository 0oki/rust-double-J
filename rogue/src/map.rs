#[derive(Debug, Clone, Copy, PartialEq, Eq)]

/// Tuile basique pour la carte. Elle possède des traits qui permettent de faire des copies et des comparaisons.
pub enum Tile {
    Rock,
    HorizontalWall,
    VerticalWall,
    RoomFloor,
    Corridor,
    Door,
    StairCase,
}

pub struct Map {
    width: usize,
    height: usize,
    tiles: Vec<Vec<Tile>>
}

pub struct Room {
    x: usize,
    y: usize,          
    width: usize,
    height: usize,
}

impl Tile {
    pub fn to_char(&self) -> char {
        match self {
            Tile::Rock => ' ',
            Tile::HorizontalWall => '-',
            Tile::VerticalWall => '|',
            Tile::RoomFloor => '.',
            Tile::Corridor => '#',
            Tile::Door => '+',
            Tile::StairCase => '%',
        }
    }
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

    pub fn render_text(&self) -> String {
        let mut result = String::new();

        for row in self.tiles() {
            for tile in row {
                result.push(tile.to_char());
            }
            result.push('\n');
        }

        result
    }

}

impl Room {

    pub fn bottom_door(&self) -> (usize, usize) {
        (self.x + 5, self.y + self.height - 1)
    }

    pub fn left_door(&self) -> (usize, usize) {
        (self.x, self.y + 3)
    }

    pub fn fits_map(&self, map: &Map) -> bool {
        self.x + self.width <= map.width() && self.y + self.height <= map.height() 
    }

}

pub fn create_room(map: &mut Map, room: &Room) {

    for y in room.y..room.y + room.height {
            for x in room.x..room.x + room.width {

                if (x == room.x + 5 && y == room.y + room.height - 1) || (x == room.x && y == room.y + 3) {
                    map.set_tile(x, y, Tile::Door);
                }

                else if y == room.y || y == room.y + room.height - 1 {
                    map.set_tile(x, y, Tile::HorizontalWall);
                }

                else if x == room.x || x == room.x + room.width - 1 {
                    map.set_tile(x, y, Tile::VerticalWall);
                }

                else {
                    map.set_tile(x, y, Tile::RoomFloor);
                }
            }
        }
}

/// Fonction qui permet de générer des couloirs horizontaux ou verticaux en fonction des coordonnées rentrées en arguments.
pub fn create_corridor(map: &mut Map, x_start: usize, y_start: usize, end_x: usize, end_y: usize) {

    // On fait la vérification extérieurement à la génération de couloirs pour éviter des problèmes sur les couloirs coudés
    if map.tile_at(x_start, y_start) != Some(Tile::Door)
    || map.tile_at(end_x, end_y) != Some(Tile::Door) {
            return;
        }

    fn create_corridor_segment(map: &mut Map, x_start: usize, y_start: usize, end_x: usize, end_y: usize) {
        // Pour les couloirs horizontaux
        if y_start == end_y {
            let x_min = x_start.min(end_x);
            let x_max = x_start.max(end_x);

            for x in x_min..=x_max {

                if map.tile_at(x, y_start) == Some(Tile::Rock) {
                    map.set_tile(x, y_start, Tile::Corridor);
                }
            }
        }

        // Pour les couloirs verticaux
        else if x_start == end_x {
            let y_min = y_start.min(end_y);
            let y_max = y_start.max(end_y);

            for y in y_min..=y_max {
                if map.tile_at(x_start, y) == Some(Tile::Rock) {
                    map.set_tile(x_start, y, Tile::Corridor);
                }
            }
        }

        // Pour les couloirs en coude
        else {
            let horizontal_first = rand::random::<bool>();

            if horizontal_first {
                // Segment horizontal
                create_corridor_segment(map, x_start, y_start, end_x, y_start);
                // Segment vertical
                create_corridor_segment(map, end_x, y_start, end_x, end_y);
            } else {
                // Segment vertical
                create_corridor_segment(map, x_start, y_start, x_start, end_y);
                // Segment horizontal
                create_corridor_segment(map, x_start, end_y, end_x, end_y);
            }
        }
    }

    create_corridor_segment(map, x_start, y_start, end_x, end_y);
    
}

pub fn generate_map() -> Map {
    let mut map = Map::new(40, 20);
    let min_width = 6;
    let max_width = 14;
    let min_height = 5;
    let max_height = 9;

    


    let (width, height) = generate_room_parameters(min_width, max_width, min_height, max_height);
    let room1 = Room { x: 8, y: 4, width, height };
    create_room(&mut map,&room1);

    let (width, height) = generate_room_parameters(min_width, max_width, min_height, max_height);
    let room2 = Room { x: 24, y: 3, width, height };
    create_room(&mut map, &room2);

    let (width, height) = generate_room_parameters(min_width, max_width, min_height, max_height);
    let room3 = Room { x: 20, y: 13, width, height };
    create_room(&mut map, &room3);

    let (x1, y1) = room1.bottom_door();
    let (x3, y3) = room3.left_door();

    create_corridor(&mut map, x1, y1, x3, y3);

    map
}

pub fn generate_room_parameters(min_width: usize, max_width: usize, min_height: usize, max_height: usize) -> (usize, usize) {
    (rand::random_range(min_width..=max_width), rand::random_range(min_height..=max_height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_creation() {
        let map = Map::new(10, 6);
        let room1 = Room{x: 0, y: 0, width: 5, height: 3};
        let room2 = Room{x: 0, y: 0, width: 12, height: 3};
        let room3 = Room{x: 0, y: 0, width: 5, height: 8};


        assert_eq!(map.width(), 10);
        assert_eq!(map.height(), 6);
        assert_eq!(map.tile_at(0, 0), Some(Tile::Rock));
        assert_eq!(map.tile_at(15, 20), None);
        assert!(room1.fits_map(&map));
        assert!(!room2.fits_map(&map));
        assert!(!room3.fits_map(&map));
    }

    #[test]
    fn test_set_tile() {
        let mut map = Map::new(10,6);

        assert!(map.set_tile(2, 3, Tile::RoomFloor));
        assert_eq!(map.tile_at(2, 3), Some(Tile::RoomFloor));
        assert!(!map.set_tile(15, 20, Tile::RoomFloor));
    }

    #[test]
    fn test_tile_to_char() {
        assert_eq!(Tile::Rock.to_char(), ' ');
        assert_eq!(Tile::HorizontalWall.to_char(), '-');
        assert_eq!(Tile::VerticalWall.to_char(), '|');
        assert_eq!(Tile::RoomFloor.to_char(), '.');
        assert_eq!(Tile::Corridor.to_char(), '#');
        assert_eq!(Tile::Door.to_char(), '+');
        assert_eq!(Tile::StairCase.to_char(), '%');
    }

    #[test]
    fn test_render_text() {
        let mut map = Map::new(3, 2);
        map.set_tile(1,1, Tile::RoomFloor);
        let result = map.render_text();

        assert_eq!(result, "   \n . \n");
    }

}