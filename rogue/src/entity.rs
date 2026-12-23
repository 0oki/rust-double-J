#[derive(Debug, Clone, Copy, PartialEq, Eq)]

use crate::map::Map
use crate::map::Tile

enum Weapon_type {
    Sword, Spear, Whip, Wand, Bow, Fist, Book,
}

enum Armor_type{
    Helmet, Chestplate, Pants, Boots, Amulet, Ring,
}

enum Effect {
    Fire, Freeze, Poison, Aura, Piche, Strength,
}

enum Class {
    Player, Cockroach, Rat, Dust_cloud, Picheur, Straaleur, Bencheur, Marie_christine, Squeleton, Kataphile, Gardien, Maid, 
}

struct Weapon {
    name: String,
    weapon_type: Weapon_type,
    range: usize,
    // zone:  implémenter des dégats de zone pour le fouet par exemple?
    damage: usize,
    crit_chance: float32,
    price: usize,
    effects: Vec<Effects>, //effets appliqués par l'objet sur sa cible
}

//getteurs
impl Weapon {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn weapon_type(&self) -> &Weapon_type {
        &self.weapon_type
    }

    pub fn range(&self) -> usize {
        self.range
    }

    pub fn damage(&self) -> usize {
        self.damage
    }

    pub fn crit_chance(&self) -> float32 {
        self.crit_chance
    }

    pub fn price(&self) -> usize {
        self.price
    }

    pub fn effects(&self) -> &[Effects] {
        &self.effects
    }
}

//methodes
impl Weapon{
    pub fn new(name: String, weapon_type: Weapon_type, range: usize, damage: usize, crit_chance: float32, price: usize, effects: Vec<Effects>) -> Self {
        self {
            name, weapon_type, range, damage, crit_chance, price, effects
        }
    }

    pub fn new_fist() -> Self {
        self {
            "Fist".to_char(), Weapon_type::Fist, 1 , 0 , 0.1 , 0 , Vec::new()
        }
    }
}

struct Armor{
    name: String,
    armor_type: Armor_type,
    defence: usize,
    effects: Vec<Effect>,
    price: usize
}

//getteurs
impl Armor {
    
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn armor_type(&self) -> &Armor_type {
        &self.armor_type
    }


    pub fn defence(&self) -> usize {
        self.defence
    }

    pub fn price(&self) -> usize {
        self.price
    }

    pub fn effects(&self) -> &[Effects] {
        &self.effects
    }
}

//methodes
impl Armor{
    pub fn new(name: String, armor_type: Armor_type, defence: usize, effects: Vec<Effect>, price: usize) -> Self {
        self {
            name, armor_type, defence, effects, price
        }
    }

    pub fn new_naked (armor_type: Armor_type) -> Self {
        self {
            "Naked".to_string(), armor_type, 0, Vec::new(), 0
        }
    }

    pub fn naked_set () -> [self, 6]{
        [new_naked(Helmet), new_naked(Chestplate), new_naked(Pants), new_naked(Boots), new_naked(Amulet), new_naked(Ring)]
    }
}

struct Entity {
    x: usize,
    y: usize,
    alive : bool,
    max_health : usize,
    defence: usize, //défence de base plus celle de l'armure
    damage: usize, //dégats de base plus ceux de l'arme active
    effects: Vec<Effect>,
    weapon_inventory: Vec<Weapon>,
    armor_inventory: Vec<Armor>,
    held_weapon: Weapon,
    wore_armor: [Armor, 6]
    health: usize,
    class: Class,
    on_tile : Tile,

    //uniquement pour le joueur
    name: Option<String>,

    //uniquement pour les npc
    is_friendly: Option<bool>,
    is_coward: Option<bool>,
}

//getteurs
impl Entity {
    pub fn x(&self) -> usize {
        self.x
    }

    pub fn y(&self) -> usize {
        self.y
    }

    pub fn alive(&self) -> bool {
        self.alive
    }

    pub fn max_health(&self) -> usize {
        self.max_health
    }

    pub fn defence(&self) -> usize {
        self.defence
    }

    pub fn damage(&self) -> usize {
        self.damage
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn weapon_inventory(&self) -> &[Weapon] {
        &self.weapon_inventory
    }

    pub fn armor_inventory(&self) -> &[Armor] {
        &self.armor_inventory
    }

    pub fn held_weapon(&self) -> &Weapon {
        &self.held_weapon
    }

    pub fn wore_armor (&self) -> &[Armor, 6] {
        &self.wore_armor
    }

    pub fn health(&self) -> usize {
        self.health
    }

    pub fn class(&self) -> &Class {
        &self.class
    }

    pub fn on_tile(&self) -> &Tile {
        &self.Tile
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref() //transforme Option<str> en Option<&str>
    }

    pub fn is_friendly(&self) -> Option<bool> {
        self.is_friendly
    }

    pub fn is_coward(&self) -> Option<bool> {
        self.is_coward
    }
}

//methodes
impl Entity {
    pub fn new (x : usize, y:usize, max_health: usize , defence: usize , class: Class, name: Option<String>, is_friendly: Option<bool>,
     is_coward: Option<bool>) -> Self {
    //defence et damage seront les stats de base de l'entité
        self {
            x: x,
            y: y,
            alive: True,
            max_health : max_health,
            defence: defence,
            damage: damage,
            effects: Vec::new(),
            weapon_inventory: Vec::new(),
            armor_inventory: Vec::new(),
            held_weapon: Weapon::new_fist(),
            wore_armor: Armor::new_naked(),
            health: max_health,
            class: class,
            on_tile : RoomFloor,

            //uniquement pour le joueur
            name: name,

            //uniquement pour les npc
            is_friendly: is_friendly,
            is_coward: is_coward
        }
    }

    pub fn move_up (&mut self, map : &mut Vec<Vec<Tile>>) {
        if map.tile_at(self.x , self.y - 1) = Some(RoomFloor) {
            map[self.x][self.y] = self.on_tile;
            self.y = self.y - 1 ;
            self.on_tile = map[self.x][self.y] ;
            map[self.x][self.y] = Tile::Entity ;
        } ;
    }
    pub fn move_down (&mut self, map : &mut Vec<Vec<Tile>>) {
        if map.tile_at(self.x , self.y + 1) = Some(RoomFloor) {
            map[self.x][self.y] = self.on_tile;
            self.y = self.y + 1 ;
            self.on_tile = map[self.x][self.y] ;
            map[self.x][self.y] = Tile::Entity ;
        } ;
    }
    pub fn move_right (&mut self, map : &mut Vec<Vec<Tile>>) {
        if map.tile_at(self.x + 1, self.y) = Some(RoomFloor) {
            map[self.x][self.y] = self.on_tile;
            self.x = self.x + 1 ;
            self.on_tile = map[self.x][self.y] ;
            map[self.x][self.y] = Tile::Entity ;
        } ;
    }
    pub fn move_left (&mut self, map : &mut Vec<Vec<Tile>>) {
        if map.tile_at(self.x - 1  , self.y ) = Some(RoomFloor) {
            map[self.x][self.y] = self.on_tile;
            self.x = self.x - 1 ;
            self.on_tile = map[self.x][self.y] ;
            map[self.x][self.y] = Tile::Entity ;
        } ;
    }

    pub fn take_damage (&mut self, damage: usize) {
        self.health = self.health.saturating_sub( damage ) ;
        if self.health = 0 {
            self.alive = false ;
        } ;
    }

    pub fn add_effect(&mut self, e: &Effect) {
        if self.effects.contains(e) {} else {
            self.effects.append(*e) ;
        } ;
    }

    pub fn attack(&self, enemy : &mut Entity) {
        let mut damage = self.damage() ;
        if rand::random_bool(self.held_weapon().crit_chance()) {
            damage = (damage * 10) / 7 ;
        } else {} ;
        enemy.take_damage( 1 + (damage * (10000/(100+150*enemy.defence()/damage))) /100 ) ;
        for e in &self.held_weapon().effects() {
            enemy.add_effect(&e) ;
        } ;
        
    }

    pub fn heal(&mut self, hp: usize) {
        self.health = max( self.max_health , self.health + hp) ;
    }
}















