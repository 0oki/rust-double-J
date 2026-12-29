use rand::seq::IndexedRandom;
use crate::dungeon::{LevelConfig};
use crate::entity::Entity;

/*
=================================
STRUCTS, ENUMS ET IMPLÉMENTATIONS
=================================
*/

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Tuile basique pour la carte. Elle possède des traits qui permettent de faire des copies et des comparaisons.
/// # Valeurs
/// * `Rock` - Tuile par défaut.
/// * `HorzontalWall` - Pour le tracé des murs horizontaux.
/// * `VerticalWall` - Pour le tracé des murs verticaux.
/// * etc.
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

impl Tile {

    /// Associe à chaque tuile son caractère Unicode.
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

    /// Vérifie si une tuile donnée peut être traversée ou non par une entité.
    pub fn is_walkable(&self) -> bool {
        matches!(
            self,
            Tile::RoomFloor
                | Tile::Corridor
                | Tile::Door
                | Tile::StairCase
        )
    }
}

/// Structure de la carte. Elle définit des dimensions et la liste de ses tuiles.
/// * `tiles` : `Vec<Vec<Tile>>` - Contient toutes les tuiles de la carte.
pub struct Map {
    width: usize,
    height: usize,
    tiles: Vec<Vec<Tile>>
}

impl Map {

    /// Constructeur de la carte.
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

    /// Récupère le contenu d'une tuile si elle est dans les bordures de la map (sinon, renvoie None). 
    /// On donne les coordonnées (x,y) recherchées en argument.
    pub fn tile_at(&self, x: usize, y: usize) -> Option<Tile> {

        if x < self.width && y < self.height {
            Some(self.tiles[y][x])
        }

        else {
            None
        }
        
    }

    /// Remplace une tuile par un type de tuile donné en (x,y). Renvoie true si la modification a été faite, false sinon.
    pub fn set_tile(&mut self, x: usize, y: usize, tile: Tile) -> bool {

        if x < self.width && y < self.height {
            self.tiles[y][x] = tile;
            true
        }

        else {
            false
        }
    }

    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        match self.tile_at(x, y) {
            Some(tile) => tile.is_walkable(),
            None => false,
        }
    }

    /// Fonction de tracé de la carte. Parcourt les tuiles de `self.tiles` et les convertit en caractères.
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

    /// Méthode permettant de sélectionner une position aléatoire dans les tuiles de sol de la carte.
    /// * Elle parcourt l'ensemble des positions pour renvoyer un vecteur de coordonnées.
    /// * `flat_map` attache chaque ligne à un itérateur et lui applique une closure.
    /// * La méthode parcourt ensuite chaque élément de chaque ligne pour récupérer les tuiles `RoomFloor` avec `then_some`.
    pub fn random_room_floor_position(&self) -> Option<(usize, usize)> {
        let positions = self.available_floor_positions();

        let mut rng = rand::rng();
        positions.choose(&mut rng).copied()
    }

    pub fn available_floor_positions(&self) -> Vec<(usize, usize)> {
        self.tiles
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, tile)| {
                    (*tile == Tile::RoomFloor).then_some((x, y))
                })
            })
            .collect()
    }

    /// Méthode permettant d'affichder toutes les entités nécessaires en overlay sur la carte
    /// # Argument
    /// * `overlays` : `&[(usize, usize, char)])` - `Vec` contenant les données nécessaires pour afficher les tuiles en overlay :
    /// pour chaque overlay, un tuple contenant la position sur la carte et le caractère correspondant.
    /// # Fonctionnement
    /// * Initialisation de l'affichage en sortie ;
    /// * Parcours d'un itérateur sur toutes les tuiles de la carte
    /// * Dans ce parcours, on parcourt ensuite les overlays pour vérifier s'il y en a un à une position (x, y) donnée.
    /// * S'il y en a un, on récupère le caractère correspondant `car` avec `then_some`
    /// * Sinon, on garde la tuile comme elle l'était aupravant avec `unwrap_or_else`.
    pub fn render_text_with_overlay(&self, overlays: &[(usize, usize, char)]) -> String {
        let mut result = String::new();

        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let car = overlays.iter()
                    .find_map(|(x_0, y_0, car)| {
                        (*x_0 == x && *y_0 == y).then_some(*car)
                    })
                    .unwrap_or_else(|| tile.to_char());

                result.push(car);
            }

            result.push('\n');
        }

        result
    }

    /// Méthode qui prend en entrée des coordonnées et des déplacements.
    /// * Renvoie un `Option<(usize, usize)>` qui contient les coordonnées d'arrivée si le déplacement a pu être effectué.
    pub fn step(&self, x: usize, y:usize, dx: isize, dy: isize) -> Option<(usize, usize)> {

        if dx.abs() > 1 || dy.abs() > 1 {
            return None;
        }

        let next_x = x.checked_add_signed(dx)?;
        let next_y = y.checked_add_signed(dy)?;

        if !self.is_walkable(next_x, next_y) {
            return None;
        }

        // On empêche le déplacement en diagonale s'il y a un mur sur le chemin
        if dx != 0 && dy != 0 {
            if !self.is_walkable(next_x, y) || !self.is_walkable(x, next_y) {
                return None;
            }
        }

        Some((next_x, next_y))
    }

}

/// Structure qui permet de dimensionner et placer les salles.
pub struct Room {
    x: usize,
    y: usize,          
    width: usize,
    height: usize,
}

impl Room {

    /// Méthode test pour s'assurer qu'une salle peut rentrer dans la carte.
    pub fn _fits_map(&self, map: &Map) -> bool {
        self.x + self.width <= map.width() && self.y + self.height <= map.height() 
    }

    /// Permet de donner le placement d'une porte en fonction de la direction `Direction` vers laquelle elle pointe.
    /// Tire une position aléatoire sur les bords (en dehors des coins).
    pub fn door_position(&self, direction: Direction) -> (usize, usize) {
        match direction {
            Direction::North => (rand::random_range(self.x + 1..=self.x + self.width - 2), self.y),
            Direction::East => (self.x + self.width - 1, rand::random_range(self.y + 1..=self.y + self.height - 2)),
            Direction::South => (rand::random_range(self.x + 1..=self.x + self.width - 2), self.y + self.height - 1),
            Direction::West => (self.x, rand::random_range(self.y + 1..=self.y + self.height - 2)),
        }
    }

}

/// Structure qui permet de dimensionner et placer les secteurs divisant la carte.
/// * `room` : `Option<Room>` - Permet de connaître la salle du secteur (s'il en a une).
pub struct Sector {
    col: usize,
    row: usize,
    width: usize,
    height: usize,
    room: Option<Room>,
}

impl Sector {

    pub fn x(&self) -> usize {
        self.col * self.width
    }

    pub fn y(&self) -> usize {
        self.row * self.height
    }

    /// Calcule un point de jonction lorsque le secteur ne contient pas de salle. Il est placé au milieu du secteur.
    pub fn junction_position(&self) -> (usize, usize) {
        (self.x() + (self.width - 1) / 2, self.y() + (self.height - 1) / 2)
    }

    /// Calcule un vecteur `Vec<usize>` contenant tous les indices linéaires des voisins d'un secteur donné.
    /// On donne `nb_cols` et `nb_rows` en entrée pour le déplacement vertical (une case verticale correspond à `nb_cols` indices).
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

/// Structure implémentant les connexions entre les secteurs.
/// # Champs
/// * `from` : `usize` - Secteur d'origine (coordonnée linéaire)
/// * `to` : `usize` - Secteur destination (coordonnée linéaire)
/// * `weight` : `usize` - Poids de la connexion. Nécessaire pour l'implémentation de l'algorithme kruskal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    from: usize,
    to: usize,
    weight: usize,
}

/// Structure Union-Find permettant de construire les groupes de secteurs pour l'algorithme kruskal.
/// # Champs
/// * `parent` : `Vec<usize>` - `parent[x]` correspond au secteur parent de x. 
/// L'objectif est de remonter à la racine (parent commun à tous les éléments du groupe).
/// * `size` : `Vec<usize>` - `size[x]` correspond au nombre d'éléments dans le groupe auquel x appartient.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {

    /// Constructeur de l'Union-Find. On initialise de la manière suivante :
    /// * Chaque élément, repéré par son indice linéaire, est initialement son propre parent ;
    /// * Ce qui signifie qu'il n'y a que des groupes de 1 élément, donc `size` est un vecteur de uns.
    pub fn new(nb_of_elements: usize) -> Self {
        Self {
            parent: (0..nb_of_elements).collect(),
            size: vec![1; nb_of_elements],
        }
    }

    /// Méthode de recherche récursive de la racine d'un élément `x` donné.
    /// On remonte progressivement la ligne d'ascendance de `x`. 
    /// Si le parent initialement indiqué dans `parent` n'était pas la racine, `find` met à jour `parent` avec la racine de `x`.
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

    /// Réalise l'union entre deux groupes auxquels appartiennent les éléments `a` et `b`.
    /// S'ils sont déjà dans le même groupe (même racine), la fonction renvoie `False`.
    /// Sinon, on fusionne le plus petit groupe avec le plus gros groupe.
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

/// Implémente la direction de déplacement d'un secteur à l'autre pour deux secteurs voisins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {

    /// Renvoie la `Direction` opposée à celle donnée en entrée. 
    /// * Exemple : `Direction::North.opposite()` renvoie `Direction::South`.
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }
}


/*
=========
FONCTIONS
=========
*/

/// Fonction principale de génération de la carte. Elle exécute les opérations suivantes :
/// * Génération aléatoire des dimensions de la grille (nombre de secteurs dans la largeur et la hauteur) ;
/// * Calcul des dimensions de la carte ;
/// * Génération du vecteur de secteurs, affectation des salles, création de la carte ;
/// * Tracé des salles ;
/// * Génération des connections entre secteurs avec l'algorithme de Kruskal, ajout de connections supplémentaires ;
/// * Tracé des corridors entre les secteurs.
pub fn generate_map(level: &LevelConfig) -> Map {
    let (nb_cols, nb_rows) = grid_dimensions(
        level.min_cols, 
        level.max_cols,
        level.min_rows, 
        level.max_rows, 
        level.min_cols * level.min_rows,
         level.max_cols * level.max_rows
        );
    let map_width = nb_cols * level.sector_width;
    let map_height = nb_rows * level.sector_height;

    let mut sectors = generate_sectors(nb_cols, nb_rows, level.sector_width, level.sector_height);
    assign_rooms(&mut sectors);

    let mut map = Map::new(map_width, map_height);

    for sector in &sectors {
        if let Some(room) = &sector.room {
            create_room(&mut map, room);
        }
    }


    let connections = generate_connections(&sectors, nb_cols, nb_rows);
    let tree = kruskal(sectors.len(), connections.clone());
    let remaining = connections.len() - tree.len();
    let extra_count = (remaining * level.extra_count) / 100; // On rajoute environ un tiers des connexions restantes
    let extra_connections = generate_extra_connections(&connections, &tree, extra_count);
    let mut all_connections = tree;
    all_connections.extend(extra_connections);

    for connection in &all_connections {
        let path = connection_path(&sectors, connection);
        map_add_path(&mut map, &path);
    }

    map
}

// --- CONSTRUCTION DE LA CARTE

/// Fonction de tracé d'une salle. 
/// Parcourt les coordonnées occupées par la salle `Room` donnée en argument et trace les structures correspondantes sur la carte.
/// * Sur les bords, trace les murs.
/// * Au centre, trace le sol.
pub fn create_room(map: &mut Map, room: &Room) {

    for y in room.y..room.y + room.height {
            for x in room.x..room.x + room.width {

                if y == room.y || y == room.y + room.height - 1 {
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

/// Fonction de génération d'un corridor entre deux points de la carte.
/// * Modifie en place un `&mut Vec<(usize, usize)>` qui contiendra les coordonnées des tuiles du corridor.
/// * La fonction traite deux cas de base : horizontal et vertical. Pour des couloirs en L, elle réalise un appel récursif.
/// # Arguments
/// * `x_start`, `y_start` - coordonnées de départ du corridor ;
/// * `end_x`, `end_y` - coordonnées d'arrivée du corridor ;
/// * `horizontal_first` : `bool` - indique pour un couloir en L s'il doit être d'abord horizontal (`true`) ou vertical (`false`).
/// * `positions` : `&mut Vec<(usize, usize)>` - le vecteur contenant les positions, modifié par l'appel de fonction.
pub fn generate_corridor(x_start: usize, y_start: usize, end_x: usize, end_y: usize, horizontal_first: bool, positions: &mut Vec<(usize, usize)>) {
    
    if y_start == end_y {
        if x_start <= end_x {
            for x in x_start..=end_x {
                positions.push((x, y_start));
            }
        } else {
            for x in (end_x..=x_start).rev() {
                positions.push((x, y_start));
            }
        }

    }

    // Pour les couloirs verticaux
    else if x_start == end_x {
        if y_start <= end_y {
            for y in y_start..=end_y {
            positions.push((x_start, y));
            }
        } else {
            for y in (end_y..=y_start).rev() {
                positions.push((x_start, y));
            }
        }

    }

    // Pour les couloirs en coude
    else {
        if horizontal_first {
            // Segment horizontal
            generate_corridor(x_start, y_start, end_x, y_start, horizontal_first, positions);
            // Segment vertical
            generate_corridor(end_x, y_start, end_x, end_y, horizontal_first, positions);
        } else {
            // Segment vertical
            generate_corridor(x_start, y_start, x_start, end_y, horizontal_first, positions);
            // Segment horizontal
            generate_corridor(x_start, end_y, end_x, end_y, horizontal_first, positions);
        }
    }

}

/// Fonction générant aléatoirement des dimensions pour une salle dans un intervalle donné en argument.
pub fn generate_room_parameters(min_width: usize, max_width: usize, min_height: usize, max_height: usize) -> (usize, usize) {
    (rand::random_range(min_width..=max_width), rand::random_range(min_height..=max_height))
}

/// Génère des dimensions aléatoires pour la grille. On définit des dimensions totales minimale et maximale.
/// * La fonction génère un couple de dimensions jusqu'à ce que celui corresponde à l'intervalle désiré.
pub fn grid_dimensions(min_width: usize, max_width: usize, min_height: usize, max_height: usize, min_total_length: usize, max_total_length: usize) -> (usize, usize) {
    loop {
        let (col, row) = (rand::random_range(min_width..=max_width), rand::random_range(min_height..=max_height));
        let total = col * row;

        if (min_total_length..=max_total_length).contains(&total) {
            return (col, row)
        }
    }
}

/// Fonction construisant le vecteur de secteurs de la carte.
/// # Arguments
/// * `nb_cols`, `nb_rows` : nombre de colonnes et de lignes de secteurs dans la carte. Déterminent la taille du vecteur.
/// * `sector_width`, `sector_height` : taille de chaque secteur (unique et commune à tous). 
fn generate_sectors(nb_cols: usize, nb_rows: usize, sector_width: usize, sector_height: usize) -> Vec<Sector> {

    let mut sectors = Vec::with_capacity(nb_cols * nb_rows);

    for i in 0..nb_rows {
        for j in 0..nb_cols {
            sectors.push(Sector{col: j, row: i, width: sector_width, height: sector_height, room: None})
        }
    }

    sectors
}

/// Assigne aléatoirement des salles aux secteurs tout en respectant la proportion minimale de 60%.
/// * Les secteurs sont choisis en prenant une partie aléatoire du segment [0, nb_secteurs - 1].
/// # Argument
/// * `sectors` : `&mut [Sector]` - reçoit le vecteur contenant tous les secteurs.
pub fn assign_rooms(sectors: &mut [Sector]) {

    sectors.iter_mut().for_each(|sector| sector.room = None); // On réinitialise tous les secteurs.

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

/// Fonction permettant de placer une salle aléatoirement dans un secteur donné en s'assurant de laisser une marge intérieure suffisante.
/// * Reçoit un secteur et des dimensions maximales de salle.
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

// --- IMPLÉMENTATION DE L'ALGORITHME DE KRUSKAL

/// Algorithme de Kruskal : détermination aléatoire d'un arbre couvrant minimum pour que toutes les salles d'un étage donné soient reliées entre elles.
/// # Arguments
/// * `nb_sectors` - nombre total de secteurs.
/// * `connections` : `Vec<Connection>` - Contient l'ensemble des connexions possibles entre les secteurs. 
/// L'algorithme les classe dans l'ordre de poids croissant, puis les choisit une par une si chacune ne relie pas deux éléments d'un même groupe.
/// Tous les secteurs seront reliés avec `nb_secteurs - 1` connexions.
pub fn kruskal(nb_sectors: usize, mut connections: Vec<Connection>) -> Vec<Connection> {

    if nb_sectors <= 1 {
        return Vec::new()
    }

    let mut uf = UnionFind::new(nb_sectors); // Initialisation de la structure Union-Find
    connections.sort_by_key(|connection| connection.weight); // Tri par poids croissant
    let mut tree = Vec::new(); // Initialisation de l'arbre couvrant

    for connection in connections {

        // Si le secteur de départ et le secteur d'arrivée de la connexion ne sont pas dans le même groupe,
        // leurs deux groupes sont fusionnés et la connexion est ajoutée à l'arbre.
        if uf.union(connection.from, connection.to) {
            tree.push(connection)
        }

        if tree.len() == nb_sectors - 1 {
            break
        }
    }

    tree
}

/// Détermine l'ensemble des connexions possibles entre les secteurs en assignant un poids aléatoire entre 1 et 1000 à chacune.
pub fn generate_connections(sectors: &[Sector], nb_cols: usize, nb_rows: usize) -> Vec<Connection> {
    let mut connections = Vec::new();

    for (index, sector) in sectors.iter().enumerate() {
        let neighbors = sector.neighbor_indices(nb_cols, nb_rows);

        for neighbor in neighbors {
            // Pour créer une seule connexion par duo de secteurs
            if neighbor > index {
                connections.push( Connection{from: index, to: neighbor, weight: rand::random_range(1..=1000)})
            }
        }
    }
        
    connections
}

/// Fonction ajoutant des connexions supplémentaires pour qu'il n'y ait pas qu'un seul chemin empruntable.
/// * Calcule la liste des connexions privées de l'arbre couvrant ;
/// * Sélectionne aléatoirement un nombre donné de connexions dans les connexions restantes.
pub fn generate_extra_connections(connections: &[Connection], tree: &[Connection], extra_count: usize) -> Vec<Connection> {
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

/// Détermine la direction du secteur A au secteur B.
pub fn direction_between(sector_a: &Sector, sector_b: &Sector) -> Direction {

    // On s'assure que les secteurs sont voisins
    assert!(
    (sector_a.col == sector_b.col
        && sector_a.row.abs_diff(sector_b.row) == 1)
    ||
    (sector_a.row == sector_b.row
        && sector_a.col.abs_diff(sector_b.col) == 1)
    );

    if sector_a.col == sector_b.col {
        if sector_a.row > sector_b.row {
            return Direction::North
        } else {
            return Direction::South
        }
    }

    else if sector_a.col > sector_b.col {
        return Direction::West
    } else {
        return Direction::East
    }
}

/// Détermine les coordonnées des deux points qui doivent être reliés entre deux secteurs (porte et/ou jonction)
/// * Si une salle doit être reliée, on génère la position d'une porte dans la direction qui convient ;
/// * Si une jonction doit être reliée, on génère la position de la jonction.
pub fn connect_endpoints(sectors: &[Sector], connection: &Connection) -> ((usize, usize),(usize, usize)) {
    let sector_a = &sectors[connection.from];
    let sector_b = &sectors[connection.to];
    let direction = direction_between(&sector_a, &sector_b);


    let point_a = match &sector_a.room {
        Some(room) => room.door_position(direction),
        None => sector_a.junction_position(),
    };

    let point_b = match &sector_b.room {
        Some(room) => room.door_position(direction.opposite()),
        None => sector_b.junction_position(),
    };

    (point_a, point_b)

}

/// Fonction qui rajoute des points par lesquels les corridors doivent passer au niveau des secteurs.
/// L'objectif est d'empêcher que les couloirs traversent des murs ou des salles.
/// * Les deux points sont générés de part et d'autre de la frontière ;
/// * Leur position est calculée en moyennant la position de départ des corridors `start_a` et `start_b`.
pub fn sector_border_points(sector_a: &Sector, sector_b: &Sector, start_a: (usize, usize), start_b: (usize, usize)) -> ((usize, usize), (usize, usize)) {
    let direction = direction_between(sector_a, sector_b);

    let candidate_y = (start_a.1 + start_b.1) / 2;
    let candidate_x = (start_a.0 + start_b.0) / 2;

    let min_x = sector_a.x() + 1;
    let max_x = sector_a.x() + sector_a.width - 2;

    let x = candidate_x.clamp(min_x, max_x);

    let min_y = sector_a.y() + 1;
    let max_y = sector_a.y() + sector_a.height - 2;

    let y = candidate_y.clamp(min_y, max_y);

    

    match direction {
        Direction::North => ((x, sector_a.y()),(x, sector_b.y() + sector_b.height - 1)),
        Direction::East => ((sector_a.x() + sector_a.width - 1, y),(sector_b.x(), y)),
        Direction::South => ((x, sector_a.y() + sector_a.height - 1),(x, sector_b.y())),
        Direction::West => ((sector_a.x(), y),(sector_b.x() + sector_b.width - 1, y)),
    }
}

/// fonction permettant de relier le point de départ d'un corridor (porte ou jonction) au point de bordure.
/// Elle fait appel pour cela à `generate_corridor`.
pub fn sector_corridor_path(start: (usize, usize), border: (usize, usize), direction: Direction) -> Vec<(usize, usize)> {

    let horizontal_first = match direction {
        Direction::East | Direction::West => true,
        Direction::North | Direction::South => false,
    };

    let mut positions = Vec::new();
    let (x_start, y_start) = start;
    let (end_x, end_y) = border;

    generate_corridor(x_start, y_start, end_x, end_y, horizontal_first, &mut positions);

    positions
}

/// Fonction reliant les deux chemins partant de deux secteurs voisins.
/// # Processus
/// * Détermination des secteurs de départ et d'arrivée et la direction de l'un à l'autre ;
/// * Détermination des points de départ et d'arrivée du corridor, ainsi que des points intermédiaires ;
/// * Détermination des deux corridors à joindre, puis ajout de l'un à l'autre.
pub fn connection_path(sectors: &[Sector], connection: &Connection) -> Vec<(usize, usize)>{
    let sector_a = &sectors[connection.from];
    let sector_b = &sectors[connection.to];

    let direction = direction_between(&sector_a, &sector_b);

    let (start_a, start_b) = connect_endpoints(sectors, connection);

    let (border_a, border_b) = sector_border_points(&sector_a, &sector_b, start_a, start_b);

    let mut path_a = sector_corridor_path(start_a, border_a, direction);

    let mut path_b = sector_corridor_path(start_b, border_b, direction.opposite());

    path_b.reverse(); // On veut parcourir le chemin de A à B
    path_a.extend(path_b); // On ajoute la partie de B à celle de A
    path_a.dedup(); // Supprime les éléments consécutifs doublons

    path_a
}

/// Fonction traçant les tuiles relatives à un corridor donné.
/// * Pour les tuiles aux extrémités, si la carte y affiche un mur, il est remplacé par une porte.
pub fn map_add_path(map: &mut Map, path: &[(usize, usize)]) {
    for (i, &(x, y)) in path.iter().enumerate() {
        let is_endpoint = i == 0 || i + 1 == path.len();

        match map.tile_at(x, y) {

            // Au niveau d'un Rock, on place un chemin.
            Some(Tile::Rock) => {
                map.set_tile(x, y, Tile::Corridor);
            }

            // Si c'est un mur en bout de chemin, on place une porte.
            Some(Tile::HorizontalWall) | Some(Tile::VerticalWall)
                if is_endpoint =>
            {
                map.set_tile(x, y, Tile::Door);
            }

            _ => {}
        }
    }
}


/*
=====
TESTS
=====
*/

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
        assert!(room1._fits_map(&map));
        assert!(!room2._fits_map(&map));
        assert!(!room3._fits_map(&map));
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
        let mut sectors = generate_sectors(3, 2, 10, 8);
        
        
        assert_eq!(sectors.len(), 6);
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(sectors[3*i + j].x(), j * 10);
                assert_eq!(sectors[3*i + j].y(), i * 8);
            }
        }

        assign_rooms(&mut sectors);

        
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

    #[test]
    fn test_door_position() {
        let (width, height) = generate_room_parameters(6, 14, 5, 9);
        let room1 = Room { x: 8, y: 4, width, height };

        let (door_x, door_y) = room1.door_position(Direction::South);

        assert_eq!(door_y, room1.y + room1.height - 1);
        assert!((room1.x + 1..room1.x + room1.width - 1).contains(&door_x));
    }

    #[test]
    fn test_direction_between() {
        let sectors = generate_sectors(3, 2, 10, 8);
        let (sector_a, sector_b) = (&sectors[0], &sectors[3]);

        assert_eq!(direction_between(sector_a, sector_b), Direction::South);
    }

    #[test]
    fn test_connect_endpoints() {
        let mut sectors = generate_sectors(2, 1, 10, 8);

        sectors[0].room = Some(Room {
            x: 2,
            y: 2,
            width: 4,
            height: 3,
        });

        let connection = Connection {
            from: 0,
            to: 1,
            weight: 10,
        };

        let endpoints = connect_endpoints(&sectors, &connection);

        assert_eq!(endpoints, ((5, 3), (14, 3)));
    }


    #[test]
    fn test_sector_border_points() {
        let sectors = generate_sectors(2, 2, 10, 8);

        let connection = Connection {
            from: 0,
            to: 1,
            weight: 10,
        };

        // secteur 0 vers secteur 1 (est)

        let (start_a, start_b) = connect_endpoints(&sectors, &connection);
        let ((x_a, y_a), (x_b, y_b)) =
            sector_border_points(&sectors[0], &sectors[1], start_a, start_b);

        assert_eq!(x_a, sectors[0].x() + sectors[0].width - 1);
        assert_eq!(x_b, sectors[1].x());
        assert_eq!(x_b, x_a + 1);
        assert_eq!(y_a, y_b);

        assert!((1..7).contains(&y_a));

    }

    #[test]
    fn test_sector_corridor_path() {
        let path = sector_corridor_path(
            (5, 3),
            (9, 4),
            Direction::East
        );

        assert!(path.contains(&(5, 3)));
        assert!(path.contains(&(9, 3)));
        assert!(path.contains(&(9, 4)));

        // Le premier segment doit être horizontal.
        assert!(path.contains(&(6, 3)));
        assert!(path.contains(&(7, 3)));
        assert!(path.contains(&(8, 3)));
    }

    #[test]
    fn test_connection_path() {
        let mut sectors = generate_sectors(2, 1, 10, 8);

        // Salle déterministe : la porte est nécessairement en (5, 3)
        sectors[0].room = Some(Room {
            x: 2,
            y: 2,
            width: 4,
            height: 3,
        });

        sectors[1].room = None;

        let connection = Connection {
            from: 0,
            to: 1,
            weight: 10,
        };

        let path = connection_path(&sectors, &connection);

        assert_eq!(path.first(), Some(&(5, 3)));
        assert_eq!(path.last(), Some(&(14, 3)));

        // On s'assure que les tuiles de chemin sont consécutives
        for pair in path.windows(2) {
            let distance = pair[0].0.abs_diff(pair[1].0)
                + pair[0].1.abs_diff(pair[1].1);

            assert_eq!(distance, 1);
        }
    }

    #[test]
    fn test_map_add_path() {
        let mut map = Map::new(12, 9);

        let room = Room {
            x: 2,
            y: 2,
            width: 6,
            height: 5,
        };

        create_room(&mut map, &room);

        let path = vec![
            (7, 4),
            (8, 4),
            (9, 4),
        ];

        map_add_path(&mut map, &path);

        assert_eq!(map.tile_at(7, 4), Some(Tile::Door));
        assert_eq!(map.tile_at(8, 4), Some(Tile::Corridor));
        assert_eq!(map.tile_at(9, 4), Some(Tile::Corridor));

        // Les autres murs de la salle sont préservés.
        assert_eq!(map.tile_at(7, 3), Some(Tile::VerticalWall));

        // Le sol de la salle est également préservé.
        assert_eq!(map.tile_at(3, 3), Some(Tile::RoomFloor));
    }

    #[test]
    fn test_tile_walkability() {
        assert!(!Tile::Rock.is_walkable());
        assert!(!Tile::HorizontalWall.is_walkable());
        assert!(!Tile::VerticalWall.is_walkable());

        assert!(Tile::RoomFloor.is_walkable());
        assert!(Tile::Corridor.is_walkable());
        assert!(Tile::Door.is_walkable());
        assert!(Tile::StairCase.is_walkable());
    }

    #[test]
    fn test_map_walkability() {
        let mut map = Map::new(5, 5);

        map.set_tile(1, 1, Tile::RoomFloor);
        map.set_tile(2, 1, Tile::Corridor);
        map.set_tile(3, 1, Tile::HorizontalWall);

        assert!(map.is_walkable(1, 1));
        assert!(map.is_walkable(2, 1));
        assert!(!map.is_walkable(3, 1));

        assert!(!map.is_walkable(10, 10));
    }

    #[test]
    fn test_render_text_with_overlay() {
        let mut map = Map::new(3, 2);
        map.set_tile(1, 1, Tile::RoomFloor);

        let overlays = [(1, 1, '@')];

        let result = map.render_text_with_overlay(&overlays);

        assert_eq!(result, "   \n @ \n");

        // Le terrain n'a pas été modifié.
        assert_eq!(map.tile_at(1, 1), Some(Tile::RoomFloor));
    }

    #[test]
    fn test_step() {
        let mut map = Map::new(5, 5);

        map.set_tile(1, 1, Tile::RoomFloor);
        map.set_tile(2, 1, Tile::Corridor);
        map.set_tile(2, 2, Tile::RoomFloor);
        map.set_tile(1, 2, Tile::RoomFloor);

        // Déplacement horizontal autorisé.
        assert_eq!(
            map.step(1, 1, 1, 0),
            Some((2, 1))
        );

        // Déplacement dans un Rock interdit.
        assert_eq!(
            map.step(1, 1, -1, 0),
            None
        );

        // Déplacement en diagonale autorisé.
        assert_eq!(
            map.step(1, 1, 1, 1),
            Some((2, 2))
        );

        // Débordement à gauche interdit.
        assert_eq!(
            map.step(0, 0, -1, 0),
            None
        );
    }

    #[test]
    fn test_diagonal_collision() {
        let mut map = Map::new(5, 5);

        map.set_tile(1, 1, Tile::RoomFloor);
        map.set_tile(2, 2, Tile::RoomFloor);
        map.set_tile(2, 1, Tile::VerticalWall);
        map.set_tile(1, 2, Tile::RoomFloor);

        assert_eq!(
            map.step(1, 1, 1, 1),
            None
        );
    }
    
}