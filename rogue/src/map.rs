use std::num::FpCategory::Infinite;

use rand::seq::IndexedRandom;
use ratatui::crossterm::style::Color::AnsiValue;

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
    Entity,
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

pub struct Sector {
    col: usize,
    row: usize,
    width: usize,
    height: usize,
    room: Option<Room>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    from: usize,
    to: usize,
    weight: usize,
}

pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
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
            Tile::Entity => 'e',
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

impl Sector {

    pub fn x(&self) -> usize {
        self.col * self.width
    }

    pub fn y(&self) -> usize {
        self.row * self.height
    }

    /// Calcule un point de jonction lorsque le secteur ne contient pas de salle
    pub fn junction_position(&self) -> (usize, usize) {
        (self.x() + (self.width - 1) / 2, self.y() + (self.height - 1) / 2)
    }

    pub fn neighbor_indices(&self, nb_cols: usize, nb_rows: usize) -> Vec<usize> {
        let mut neighbors = Vec::new();
        let index = self.row * nb_cols + self.col;

        if self.col != 0 {
            neighbors.push(index - 1)
        }

        if self.col != nb_cols - 1 {
            neighbors.push(index + 1)
        }

        if self.row != 0 {
            neighbors.push(index - nb_cols)
        }

        if self.row != nb_rows - 1 {
            neighbors.push(index + nb_cols)
        }

        neighbors
    }

}

impl UnionFind {

    pub fn new(nb_of_elements: usize) -> Self {
        Self {
            parent: (0..nb_of_elements).collect(),
            size: vec![1; nb_of_elements],
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        
        if self.parent[x] == x {
            x
        }

        else {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
            root
        }
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let root_a = self.find(a);
        let root_b = self.find(b);

        if root_a == root_b {
            false
        }

        else {
            let max_root = if self.size[root_a] >= self.size[root_b] {root_a} else {root_b};
            let min_root = if root_a == max_root {root_b} else {root_a};
            self.parent[min_root] = max_root;
            self.size[max_root] += self.size[min_root];
            true
        }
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

/// Génère des dimensions aléatoires pour la grille. On définit des dimensions minimale et maximale.
pub fn grid_dimensions(min_length: usize, max_length: usize, min_total_length: usize, max_total_length: usize) -> (usize, usize) {
    loop {
        let (col, row) = (rand::random_range(min_length..=max_length), rand::random_range(min_length..=max_length));
        let total = col * row;

        if (min_total_length..=max_total_length).contains(&total) {
            return (col, row)
        }
    }
}

pub fn generate_sectors(nb_cols: usize, nb_rows: usize, sector_width: usize, sector_height: usize) -> Vec<Sector> {

    let mut sectors = Vec::with_capacity(nb_cols * nb_rows);

    for i in 0..nb_rows {
        for j in 0..nb_cols {
            sectors.push(Sector{col: j, row: i, width: sector_width, height: sector_height, room: None})
        }
    }

    assign_rooms(&mut sectors);

    sectors
}

pub fn assign_rooms(sectors: &mut [Sector]) {

    sectors.iter_mut().for_each(|sector| sector.room = None); // On remet tous les secteurs sans salle.

    let min_rooms = (sectors.len() * 3 + 4) / 5; //+4 pour arrondir vers le haut
    let room_count = rand::random_range(min_rooms..=sectors.len());
    let indices: Vec<usize> = (0..sectors.len()).collect();

    let mut rng = rand::rng();
    let choice: Vec<usize> = indices.sample(&mut rng, room_count).copied().collect();

    for i in choice {
        let room = generate_room_in_sector(&sectors[i], 4, 3);
        sectors[i].room = Some(room);
    }

}

pub fn generate_room_in_sector(sector: &Sector, min_width: usize, min_height: usize) -> Room {

    // On vérifie que la salle peut bien être générée
    assert!(sector.width >= min_width + 2);
    assert!(sector.height >= min_height + 2);

    let (room_width, room_height) = generate_room_parameters(min_width, sector.width - 2, min_height, sector.height - 2);
    let (x_min, x_max) = (sector.x() + 1, sector.x() + sector.width - room_width - 1);
    let (y_min, y_max) = (sector.y() + 1, sector.y() + sector.height - room_height - 1);

    let (room_x, room_y) = (rand::random_range(x_min..=x_max), rand::random_range(y_min..=y_max));

    Room{x: room_x, y: room_y, width: room_width, height: room_height}
}


pub fn generate_connections(sectors: &[Sector], nb_cols: usize, nb_rows: usize) -> Vec<Connection> {
    let mut connections = Vec::new();

    for (index, sector) in sectors.iter().enumerate() {
        let neighbors = sector.neighbor_indices(nb_cols, nb_rows);

        for neighbor in neighbors {
            // Pour créer une seule connexion par duo
            if neighbor > index {
                connections.push( Connection{from: index, to: neighbor, weight: rand::random_range(1..=1000)})
            }
        }
    }
        
    connections
}

pub fn kruskal(nb_sectors: usize, mut connections: Vec<Connection>) -> Vec<Connection> {

    if nb_sectors <= 1 {
        return Vec::new()
    }

    let mut uf = UnionFind::new(nb_sectors);
    connections.sort_by_key(|connection| connection.weight);
    let mut tree = Vec::new();

    for connection in connections {
        if uf.union(connection.from, connection.to) {
            tree.push(connection)
        }

        if tree.len() == nb_sectors - 1 {
            break
        }
    }

    tree
}

pub fn generate_extra_connections(connections: &[Connection], tree: &[Connection], mut extra_count: usize) -> Vec<Connection> {
    let mut extra_connections_list: Vec<Connection> = Vec::new();

    

    for connection in connections {
        if !tree.contains(connection) {
            extra_connections_list.push(*connection)
        }
    }

    let extra_count = extra_count.min(extra_connections_list.len());

    let mut rng = rand::rng();
    let indices: Vec<usize> = (0..extra_connections_list.len()).collect();
    let choice: Vec<usize> = indices.sample(&mut rng, extra_count).copied().collect();

    let mut extra_connections = Vec::new();
    for i in choice {
        extra_connections.push(extra_connections_list[i])
    }

    extra_connections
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

    #[test]
    fn test_generate_sectors() {
        let sectors = generate_sectors(3, 2, 10, 8);
        
        
        assert_eq!(sectors.len(), 6);
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(sectors[3*i + j].x(), j * 10);
                assert_eq!(sectors[3*i + j].y(), i * 8);
            }
        }
        
        let room_sectors_nb = sectors.iter().filter(|sector| sector.room.is_some()).count();
        assert!(room_sectors_nb * 5 >= 3 * 6);
        
    }

    #[test]
    fn test_generate_room_in_sector() {
        let sector = &generate_sectors(1, 1, 10, 8)[0];
        let room = generate_room_in_sector(sector, 4, 3);

        assert!((4..=8).contains(&room.width));
        assert!((3..=6).contains(&room.height));
        assert!(room.x >= sector.x() + 1 && room.y >= sector.y() + 1);
        assert!(room.x <= sector.x() + sector.width - room.width - 1 && room.y <= sector.y() + sector.height - room.height - 1);
    }

    #[test]
    fn test_junction_position() {
        let sectors = generate_sectors(2, 2, 9, 7);
        let (sector1, sector2) = (&sectors[0], &sectors[3]);
        let (junction_x1, junction_y1) = sector1.junction_position();
        let (junction_x2, junction_y2) = sector2.junction_position();

        assert_eq!(junction_x1, 4);
        assert_eq!(junction_y1, 3);
        assert_eq!(junction_x2, 13);
        assert_eq!(junction_y2, 10);
    }

    #[test]
    fn test_neighbor_indices() {
        let sectors = generate_sectors(3, 2, 10, 8);
        assert_eq!(sectors[1].neighbor_indices(3, 2), vec![0, 2, 4]);
        assert_eq!(sectors[0].neighbor_indices(3, 2), vec![1, 3]);
        assert_eq!(sectors[5].neighbor_indices(3, 2), vec![4, 2]);
    }

    #[test]
    fn test_generate_connections() {
        let sectors = generate_sectors(3, 2, 10, 8);
        let connections = generate_connections(&sectors, 3, 2);

        assert_eq!(connections.len(), 7);
        assert!(connections.iter().all(|c| c.from != c.to));
    }

    #[test]
    fn test_union_find() {
        let mut uf = UnionFind::new(5);

        assert!(uf.union(0, 1));
        assert!(uf.union(1, 2));

        // 0 et 2 sont déjà connectés.
        assert!(!uf.union(0, 2));

        assert!(uf.union(3, 4));

        // Les groupes {0, 1, 2} et {3, 4} sont encore distincts.
        assert!(uf.union(2, 3));

        assert_eq!(uf.find(0), uf.find(4));
    }

    #[test]
    fn test_kruskal() {

        let sectors = generate_sectors(3, 2, 10, 8);
        let connections = generate_connections(&sectors, 3, 2);

        
        // Vérification du nombre de connexions
        let tree = kruskal(sectors.len(), connections.clone());
    
        assert_eq!(tree.len(), 5);

        // Vérification des propriétés du groupe
        let mut uf = UnionFind::new(sectors.len());
        
        for connection in &tree {
            // On vérifie qu'il n'y a pas de cycles
            assert!(uf.union(connection.from, connection.to));
        }

        let root = uf.find(0);

        for i in 1..sectors.len() {
            // On vérifie que tout le monde est relié (même racine pour tout le monde)
            assert_eq!(uf.find(i), root); 
        }
        
    }

    #[test]
    fn test_generate_extra_connections() {
        let sectors = generate_sectors(3, 2, 10, 8);
        let connections = generate_connections(&sectors, 3, 2);

        let tree = kruskal(sectors.len(), connections.clone());
        let extra_connections = generate_extra_connections(&connections, &tree, 1);

        assert_eq!(extra_connections.len(), 1);
        assert_eq!(tree.len() + extra_connections.len(), 6);

        // On s'assure que les extrémités de la connexion supplémentaire sont effectivement déjà reliées.
        let mut uf = UnionFind::new(sectors.len());

        for connection in &tree {
            assert!(uf.union(connection.from, connection.to));
        }

        assert!(!uf.union(
            extra_connections[0].from,
            extra_connections[0].to
        ));
            }

}