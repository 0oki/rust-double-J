//choses à implémenter:
//knockback, zone damage, failure_chance, awake, stealth, esquive, drop_rate, retravailler les effects pour les rendre utiles: temps de vie, dégats, soin etc

use crate::map::Map ;
use crate::map::Tile ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
    Sword, Spear, Whip, Wand, Bow, Fist, Book,
} 

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmorType{
    Helmet, Chestplate, Pants, Boots, Amulet, Ring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Fire, Freeze, Poison, Aura, Piche, Strength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Player, Cockroach, Rat, DustCloud, Picheur, Straaleur, Bencheur, MarieChristine, Squeleton, Kataphile, Gardien, Maid, 
}

impl Class {

    pub fn glyph(&self) -> char {
        match self {
            Class::Player => '@',
            Class::Cockroach => 'c',
            Class::Rat => 'r',
            Class::DustCloud => 'd',
            Class::Picheur => 'p',
            Class::Straaleur => 's',
            Class::Bencheur => 'b',
            Class::MarieChristine => 'M',
            Class::Squeleton => 'S',
            Class::Kataphile => 'K',
            Class::Gardien => 'G',
            Class::Maid => 'm',
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Weapon {
    name: String,
    weapon_type: WeaponType,
    range: usize,
    // zone:  implémenter des dégats de zone pour le fouet par exemple?
    // knockback: 
    damage: usize,
    crit_chance: f64,
    price: usize,
    effects: Vec<Effect>, //effets appliqués par l'objet sur sa cible,
    level: usize,
}

//getteurs
impl Weapon {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn weapon_type(&self) -> &WeaponType {
        &self.weapon_type
    }

    pub fn range(&self) -> usize {
        self.range
    }

    pub fn damage(&self) -> usize {
        self.damage
    }

    pub fn crit_chance(&self) -> f64 {
        self.crit_chance
    }

    pub fn price(&self) -> usize {
        self.price
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn level(&self) -> usize {
        self.level
    }
}

//with_
impl Weapon {
    pub fn with_name(self, name: String) -> Self {
        Self::new(name, self.weapon_type, self.range, self.damage, self.crit_chance, self.price, self.effects, self.level)
    }

    pub fn with_type(self, weapon_type: WeaponType) -> Self {
        Self::new(self.name, weapon_type, self.range, self.damage, self.crit_chance, self.price, self.effects, self.level)
    }

    pub fn with_range(self, range: usize) -> Self {
        Self::new(self.name, self.weapon_type, range, self.damage, self.crit_chance, self.price, self.effects, self.level)
    }

    pub fn with_damage(self, damage: usize) -> Self {
        Self::new(self.name, self.weapon_type, self.range, damage, self.crit_chance, self.price, self.effects, self.level)
    }

    pub fn with_crit_chance(self, crit_chance : f64) -> Self {
        Self::new(self.name, self.weapon_type, self.range, self.damage, crit_chance, self.price, self.effects, self.level)
    }

    pub fn with_price(self, price : usize) -> Self {
        Self::new(self.name, self.weapon_type, self.range, self.damage, self.crit_chance, price, self.effects, self.level)
    }

    pub fn with_effects(self, effects: Vec<Effect>) -> Self {
        Self::new(self.name, self.weapon_type, self.range, self.damage, self.crit_chance, self.price, effects, self.level)
    }

    pub fn with_level(self, level : usize) -> Self {
        Self::new(self.name, self.weapon_type, self.range, self.damage, self.crit_chance, self.price, self.effects, level)
    }
}

//methodes
impl Weapon {
    pub fn new(
        name: String,
        weapon_type: WeaponType,
        range: usize,
        damage: usize,
        crit_chance: f64,
        price: usize,
        effects: Vec<Effect>, 
        level: usize,
    ) -> Self {
        Self {
            name,
            weapon_type,
            range,
            // zone: implémenter des dégats de zone pour le fouet par exemple?
            // knockback:
            damage,
            crit_chance,
            price,
            effects,
            level,
        }
    }

    ///crée un poing, sert d'arme de base
    pub fn new_fist() -> Self {
        Self {
            name: String::from("Fist"),
            weapon_type: WeaponType::Fist,
            range: 1,
            damage: 0,
            crit_chance: 0.1,
            price: 0,
            effects: Vec::new(),
            level: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Armor{
    name: String,
    armor_type: ArmorType,
    defence: usize,
    effects: Vec<Effect>,
    price: usize,
    level : usize,
}

//getteurs
impl Armor {
    
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn armor_type(&self) -> &ArmorType {
        &self.armor_type
    }

    pub fn defence(&self) -> usize {
        self.defence
    }

    pub fn price(&self) -> usize {
        self.price
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn level(&self) -> usize {
        self.level
    }
}

//with_
impl Armor {
    pub fn with_name(self, name: String) -> Self {
        Self::new(name, self.armor_type, self.defence, self.effects, self.price, self.level,)
    }

    pub fn with_type(self, armor_type: ArmorType) -> Self {
        Self::new(self.name, armor_type, self.defence, self.effects, self.price, self.level,)
    }

    pub fn with_defence(self, defence : usize) -> Self {
        Self::new(self.name, self.armor_type, defence, self.effects, self.price, self.level,)
    }

    pub fn with_effects(self, effects : Vec<Effect>) -> Self {
        Self::new(self.name, self.armor_type, self.defence, effects, self.price, self.level,)
    }

    pub fn with_price(self, price: usize) -> Self {
        Self::new(self.name, self.armor_type, self.defence, self.effects, price, self.level,)
    }

    pub fn with_level(self, level : usize) -> Self {
        Self::new(self.name, self.armor_type, self.defence, self.effects, self.price, level,)
    }
}

//methodes
impl Armor{
    pub fn new(name: String, armor_type: ArmorType, defence: usize, effects: Vec<Effect>, price: usize,level:usize) -> Self {
        Self {
            name, armor_type, defence, effects, price,level
        }
    }

    ///crée une pièce d'armure nue
    pub fn new_naked(armor_type: ArmorType) -> Self {
        Self {
            name: {
                match armor_type {
                    ArmorType::Helmet => String::from("no Helmet"),
                    ArmorType::Chestplate => String::from("no Chestplate"),
                    ArmorType::Pants => String::from("no Pants"),
                    ArmorType::Boots => String::from("no Boots"),
                    ArmorType::Amulet => String::from("no Amulet"),
                    ArmorType::Ring => String::from("no Ring"),
                }
            },
            armor_type: armor_type,
            defence: 0,
            effects: Vec::new(),
            price: 0,
            level:0
        }
    }

    ///crée le set de base, l'armure sans armure
    pub fn naked_set() -> [Self; 6]{
        [Armor::new_naked(ArmorType::Helmet),
        Armor::new_naked(ArmorType::Chestplate),
        Armor::new_naked(ArmorType::Pants),
        Armor::new_naked(ArmorType::Boots),
        Armor::new_naked(ArmorType::Amulet),
        Armor::new_naked(ArmorType::Ring)]
    }
}

pub struct Entity {
    x: usize,
    y: usize,
    alive : bool,
    max_health : usize,
    defence: usize, //défence totale armure comprise
    damage: usize, //dégats totaux arme comprise
    effects: Vec<Effect>,
    weapon_inventory: Vec<Weapon>,
    armor_inventory: Vec<Armor>,
    held_weapon: Weapon,
    wore_armor: [Armor; 6],
    health: usize,
    class: Class,
    on_tile : Tile,
    name: String,
    level: usize,
    xp: usize,
    xp_max: usize,
    is_friendly: bool, //true pour le joueur
    is_coward: bool, //false pour le joueur :)
}

//getteurs
impl Entity {
    pub fn x(&self) -> usize {
        self.x
    }

    pub fn y(&self) -> usize {
        self.y
    }

    pub fn position(&self) -> (usize, usize) {
        (self.x, self.y)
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

    pub fn wore_armor (&self) -> &[Armor; 6] {
        &self.wore_armor
    }

    pub fn health(&self) -> usize {
        self.health
    }

    pub fn class(&self) -> &Class {
        &self.class
    }

    pub fn on_tile(&self) -> &Tile {
        &self.on_tile
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn level(&self) -> usize {
        self.level
    }

    pub fn xp(&self) -> usize {
        self.xp
    }

    pub fn xp_max(&self) -> usize {
        self.xp_max
    }

    pub fn is_friendly(&self) -> bool {
        self.is_friendly
    }

    pub fn is_coward(&self) -> bool {
        self.is_coward
    }

    pub fn helmet(&self) -> &Armor {
        &self.wore_armor[0]
    }

    pub fn chestplate(&self) -> &Armor {
        &self.wore_armor[1]
    }

    pub fn pants(&self) -> &Armor {
        &self.wore_armor[2]
    }

    pub fn boots(&self) -> &Armor {
        &self.wore_armor[3]
    }

    pub fn amulet(&self) -> &Armor {
        &self.wore_armor[4]
    }

    pub fn ring(&self) -> &Armor {
        &self.wore_armor[5]
    }
}

//with_ pour simplifier on considère les entités systématiqement mutables
impl Entity{
    pub fn with_max_health(mut self, max_health: usize) -> Self {
        self.set_max_health(max_health);
        self
    }

    ///crée une nouvelle entité avec max_health et le rend toute sa vie
    pub fn with_max_health_heal(mut self, max_health: usize) -> Self {
        self.set_max_health(max_health);
        self
    }

    pub fn with_defence(mut self, defence : usize) -> Self {
        self.set_defence(defence);
        self
    }

    pub fn with_damage(mut self, damage : usize) -> Self {
        self.set_damage(damage);
        self
    }

    pub fn with_name(mut self, name : String) -> Self {
        self.name = name;
        self
    }

    ///crée l'entité avec un certain niveau de base, et une barre d'xp adaptée.
    pub fn with_level(mut self, level : usize) -> Self {
        self.level = level;
        self.xp_max =  {let mut a = 10usize; for _ in 1..self.level {a = a*15/10;}; a};
        self
    }

    pub fn with_friendlyness(mut self, is_friendly : bool) -> Self {
        self.is_friendly = is_friendly;
        self
    }

    pub fn with_cowardness(mut self, is_coward : bool) -> Self {
        self.is_coward = is_coward;
        self
    }

}

//setteurs et modificateurs d'état
impl Entity {
    pub fn set_x(&mut self, x: usize) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: usize) {
        self.y = y;
    }

    pub fn set_max_health(&mut self, max_health: usize) {
        self.max_health = max_health;
    }

    pub fn set_health(&mut self, health: usize) {
        self.health = health;
    }

    pub fn set_damage(&mut self, damage: usize) {
        self.damage = damage;
    }

    pub fn set_defence(&mut self, defence: usize) {
        self.defence = defence;
    }

    pub fn set_held_weapon(&mut self, weapon: Weapon) {
        self.held_weapon = weapon;
    }

    ///ajoute un effect au joueur s'il ne l'a pas déjà
    pub fn add_effect(&mut self, e: &Effect) {
        if self.effects.contains(e) {} else {
            self.effects.push(*e) ;
        } ;
    }

    ///remplace l'armure équipée par l'armure en argument et la range dans l'inventaire. Attention: ne retire pas l'armure en argument de l'inventaire.
    pub fn replace_armor(&mut self, armor:&Armor) {
        if armor.level() <= self.level() {
            for i in &armor.effects{
                self.add_effect(i);
            };
            match armor.armor_type() {
                ArmorType::Helmet => {let old_armor = self.wore_armor[0].clone(); self.wore_armor[0] = armor.clone();self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
                ArmorType::Chestplate => {let old_armor = self.wore_armor[1].clone(); self.wore_armor[1] = armor.clone() ;self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
                ArmorType::Pants => {let old_armor = self.wore_armor[2].clone(); self.wore_armor[2] = armor.clone() ;self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
                ArmorType::Boots => {let old_armor = self.wore_armor[3].clone(); self.wore_armor[3] = armor.clone() ;self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
                ArmorType::Amulet => {let old_armor = self.wore_armor[4].clone(); self.wore_armor[4] = armor.clone() ;self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
                ArmorType::Ring => {let old_armor = self.wore_armor[5].clone(); self.wore_armor[5] = armor.clone() ;self.set_defence(self.defence()-old_armor.defence()+armor.defence()); self.armor_inventory.push(old_armor);},
            }
        }
    }

    ///remplace l'arme équipée par l'arme en argument et la range dans l'inventaire. Attention: ne retire pas l'arme en argument de l'inventaire.
    pub fn replace_weapon(&mut self, weapon:&Weapon) {
        if weapon.level() <= self.level() {
            let old_weapon = self.held_weapon.clone();
            self.set_damage(self.damage()-old_weapon.damage()+weapon.damage());
            self.held_weapon = weapon.clone();
            self.weapon_inventory.push(old_weapon);
        }
    }

    ///augmente le niveau de l'entité de 1
    pub fn level_up(&mut self) {
        self.level = self.level() + 1;
        self.max_health = (self.max_health + 1)*(100 + 100/(1 + self.level/2))/100;
        self.health = self.max_health;
        self.defence = (self.defence + 1)*(100 + 100/(1 + self.level/2))/100;
        self.damage = (self.damage + 1)*(100 + 100/(1 + self.level/2))/100;
        self.xp = 0;
        self.xp_max = self.xp_max * 15 / 10;
    }

    ///ajoute xp XP à l'entité et augmente éventuellement le niveau, récursivement
    pub fn add_xp(&mut self, xp:usize) {
        self.xp = self.xp + xp;
        if self.xp > self.xp_max {
            let a = self.xp - self.xp_max;
            self.level_up();
            self.add_xp(a);
        }
    }
}

//methodes
impl Entity {
    pub fn new (x : usize, y:usize, max_health: usize , defence: usize ,damage:usize, class: Class, name: String, level:usize, is_friendly: bool,
     is_coward: bool) -> Self {
    //defence et damage seront les stats de base de l'entité
        Self {
            x: x,
            y: y,
            alive: true,
            max_health : max_health,
            defence: defence,
            damage: damage,
            effects: Vec::new(),
            weapon_inventory: Vec::new(),
            armor_inventory: Vec::new(),
            held_weapon: Weapon::new_fist(),
            wore_armor: Armor::naked_set(),
            health: max_health,
            class: class,
            on_tile : Tile::RoomFloor,
            name: name,
            level: level,
            xp: 0usize,
            xp_max: {let mut a = 10usize; for _ in 1..level {a = a*15/10;}; a},
            is_friendly: is_friendly,
            is_coward: is_coward,
        }
    }

    ///crée un enemi tout nul de position x et y et de classe Class
    fn new_enemy(x:usize, y: usize, class:Class) -> Self {
        Self {
            x: x,
            y: y,
            alive: true,
            max_health : 20,
            defence: 0,
            damage: 0,
            effects: Vec::new(),
            weapon_inventory: Vec::new(),
            armor_inventory: Vec::new(),
            held_weapon: Weapon::new_fist(),
            wore_armor: Armor::naked_set(),
            health: 20,
            class: class,
            on_tile : Tile::RoomFloor,
            name: String::from("ennemi sans nom"),
            level: 1,
            xp: 0usize,
            xp_max: 10usize,
            is_friendly: false,
            is_coward: true,
        }
    }

    //crée le joueur comme au commencement à la position x, y et au nom name
    fn new_player(x:usize,y:usize,name:String) -> Self {
        Self {
            x: x,
            y: y,
            alive: true,
            max_health : 20,
            defence: 5,
            damage: 5,
            effects: Vec::new(),
            weapon_inventory: Vec::new(),
            armor_inventory: Vec::new(),
            held_weapon: Weapon::new_fist(),
            wore_armor: Armor::naked_set(),
            health: 20,
            class: Class::Player,
            on_tile : Tile::RoomFloor,
            name: name,
            level: 1,
            xp: 0usize,
            xp_max: 10usize,
            is_friendly: true,
            is_coward: false,
        }
    }

    ///bouge l'entité d'une case vers le haut si possible et modifie la carte en conséquence.
    pub fn move_up (&mut self, map : &mut Map) {
        if map.tile_at(self.x() , self.y() - 1) == Some(Tile::RoomFloor) {
            let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
            self.y = self.y() - 1 ;
            self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
            let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
        } ;
    }
    ///bouge l'entité d'une case vers le bas si possible et modifie la carte en conséquence.
    pub fn move_down (&mut self, map : &mut Map) {
        if map.tile_at(self.x() , self.y() + 1) == Some(Tile::RoomFloor) {
            let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
            self.y = self.y() + 1 ;
            self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
            let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
        } ;
    }
    ///bouge l'entité d'une case vers la droite si possible et modifie la carte en conséquence.
    pub fn move_right (&mut self, map : &mut Map) {
        if map.tile_at(self.x() + 1, self.y()) == Some(Tile::RoomFloor) {
            let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
            self.x = self.x() + 1 ;
            self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
            let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
        } ;
    }
    ///bouge l'entité d'une case vers la gauche si possible et modifie la carte en conséquence.
    pub fn move_left (&mut self, map : &mut Map) {
        if map.tile_at(self.x() - 1  , self.y() ) == Some(Tile::RoomFloor) {
            let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
            self.x = self.x() - 1 ;
            self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
            let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
        } ;
    }
    
    pub fn test(x: usize, y:usize) -> Self {
        Entity::new(x, y, 10, 0, 1, Class::DustCloud, "Test".to_string(), 1, true, true)
    }

    // ///bouge l'entité d'une case vers le haut si possible et modifie la carte en conséquence.
    // pub fn move_up (&mut self, map : &mut Map) {
    //     if map.tile_at(self.x() , self.y() - 1) == Some(Tile::RoomFloor) {
    //         let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
    //         self.y = self.y() - 1 ;
    //         self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
    //         let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
    //     } ;
    // }
    // ///bouge l'entité d'une case vers le bas si possible et modifie la carte en conséquence.
    // pub fn move_down (&mut self, map : &mut Map) {
    //     if map.tile_at(self.x() , self.y() + 1) == Some(Tile::RoomFloor) {
    //         let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
    //         self.y = self.y() + 1 ;
    //         self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
    //         let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
    //     } ;
    // }
    // ///bouge l'entité d'une case vers la droite si possible et modifie la carte en conséquence.
    // pub fn move_right (&mut self, map : &mut Map) {
    //     if map.tile_at(self.x() + 1, self.y()) == Some(Tile::RoomFloor) {
    //         let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
    //         self.x = self.x() + 1 ;
    //         self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
    //         let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
    //     } ;
    // }
    // ///bouge l'entité d'une case vers la gauche si possible et modifie la carte en conséquence.
    // pub fn move_left (&mut self, map : &mut Map) {
    //     if map.tile_at(self.x() - 1  , self.y() ) == Some(Tile::RoomFloor) {
    //         let _ = map.set_tile(self.x(),self.y(),*self.on_tile());
    //         self.x = self.x() - 1 ;
    //         self.on_tile = map.tile_at(self.x(),self.y()).unwrap() ;
    //         let _ = map.set_tile(self.x(),self.y(),Tile::Entity) ;
    //     } ;
    // }

    ///retire les points de vie en argument à l'entité, la tue si besoin
    pub fn take_damage (&mut self, damage: usize) {
        self.health = self.health().saturating_sub( damage ) ;
        if self.health() == 0 {
            self.alive = false ;
        } ;
    }

    ///permet à une entité d'en attaquer une autre. gère la mort, l'XP, le loot
    pub fn attack(&mut self, target : &mut Entity) {
        if target.alive() {
            //on inflige les dégats et les effets
            let mut damage = self.damage() + self.held_weapon().damage() ;
            if rand::random_bool(self.held_weapon().crit_chance()) {
                damage = (damage * 10) / 7 ;
            } ;
            target.take_damage( 1 + (damage * (10000/(100+150*target.defence()/damage))) /100 ) ;
            for e in self.held_weapon().effects() {
                target.add_effect(&e) ;
            } ;
            //en cas de mort de l'ennemi: xp et loot
            if !target.alive {
                self.add_xp(5*target.level() + target.max_health()/2 + 5*target.damage() + 5*target.defence() );
                for armor in &target.armor_inventory {
                    if !self.armor_inventory.contains(&armor) {
                        self.armor_inventory.push(armor.clone());
                    };
                };
                for weapon in &target.weapon_inventory {
                    if !self.weapon_inventory.contains(&weapon) {
                        self.weapon_inventory.push(weapon.clone());
                    };
                };
            };
        }
    }

    ///rends de la vie à une entité, dans la mesure de max_life
    pub fn heal(&mut self, hp: usize) {
        self.health = std::cmp::min( self.max_health() , self.health() + hp) ;
    }
}

#[cfg(test)]
mod tests_entity {
    use super::*;

    #[test]
    fn test_attack() {
        let mut player = Entity::new(
            0, 0, 100, 0, 1,
            Class::Player, 
            String::from("Joueur"),1, true, false
        );

        let mut enemy = Entity::new(
            0, 0, 20, 0, 1,
            Class::Cockroach, 
            String::from("Cafard"),1, false, true
        );

        player.attack(&mut enemy);
        assert_eq!(enemy.health(), 18);
        enemy.heal(3);
        assert_eq!(enemy.health(),20);
    }

    #[test]
    fn test_effect() {
        let mut enemy = Entity::new(
            0, 0, 20, 0, 1,
            Class::Cockroach, 
            String::from("Cafard"),1, false, true
        );

        enemy.add_effect(&Effect::Fire);
        assert_eq!(enemy.effects(), vec![Effect::Fire]);
    }

    #[test]
    fn test_replace_armor() {
        let mut player = Entity::new(
            0,0,20,0,1,
            Class::Player, 
            String::from("Joueur"),1,true, false
        );

        let good_helm = Armor::new(String::from("good_helm"), ArmorType::Helmet, 10, Vec::new(), 20, 0);

        player.replace_armor(&good_helm);
        assert_eq!(player.helmet().defence(), good_helm.defence());
        assert_eq!(player.armor_inventory(), &vec![Armor::new_naked(ArmorType::Helmet)])
    }

    #[test]
    fn test_defence () {
        let mut player = Entity::new(
            0, 0, 100, 0, 100,
            Class::Player, 
            String::from("Joueur"),1, true, false
        );

        let mut enemy = Entity::new(
            0, 0, 2000, 10000, 0,
            Class::Cockroach, 
            String::from("Le rock impénétrable"),1, false, true
        );

        player.attack(&mut enemy);
        assert_eq!(enemy.health(), 1999);
    }

    #[test]
    fn test_kill () {
        let mut player = Entity::new(
            0, 0, 100, 0, 180,
            Class::Player, 
            String::from("Joueur"), 1, true, false
        );

        let mut enemy = Entity::new(
            0, 0, 20, 0, 0,
            Class::Cockroach, 
            String::from("Glosse nouille"),1, false, true
        );

        player.attack(&mut enemy);
        assert_eq!(enemy.alive(), false);
    }

}













