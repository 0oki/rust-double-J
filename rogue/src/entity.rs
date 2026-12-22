
enum Weapon {
    Sword, Wand, Bow, 
}

enum Effect {
    Fire, Cold, Poison, Aura,
}

struct Object {
    name: String,
    weapon_type: Weapon,
    range: u16,
    damage: u16,
    crit_chance: u8,
    price: u32,
    effects: Vec<Effects>, //effets appliqués par l'objet sur sa cible
}

impl Object {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn weapon_type(&self) -> &Weapon {
        &self.weapon_type
    }

    pub fn range(&self) -> u16 {
        self.range
    }

    pub fn damage(&self) -> u16 {
        self.damage
    }

    pub fn crit_chance(&self) -> u8 {
        self.crit_chance
    }

    pub fn price(&self) -> u32 {
        self.price
    }

    pub fn effects(&self) -> &[Effects] {
        &self.effects
    }
}

enum Class {
    Player, Cockroach, Rat, Dust_cloud, Picheur, Straaleur, Bencheur, Marie_christine, Squeleton, Kataphile, Gardien, Maid, 
}

struct Entity {
    x: u16,
    y: u16,
    defence: u16,
    base_damage: u16, //dégats qui seraient donnés si la cible était sans défence
    effects: Vec<Effect>,
    health: u16,
    class: Class,

    //uniquement pour le joueur
    name: Option<String>,

    //uniquement pour les npc
    is_friendly: Option<bool>,
    is_coward: Option<bool>,
}

impl Entity {
    pub fn x(&self) -> u16 {
        self.x
    }

    pub fn y(&self) -> u16 {
        self.y
    }

    pub fn defence(&self) -> u16 {
        self.defence
    }

    pub fn base_damage(&self) -> u16 {
        self.base_damage
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn health(&self) -> u16 {
        self.health
    }

    pub fn class(&self) -> &Class {
        &self.class
    }

    //uniquement pour le joueur
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref() //transforme Option<str> en Option<&str>
    }

    //uniquement pour les npc
    pub fn is_friendly(&self) -> Option<bool> {
        self.is_friendly
    }

    pub fn is_coward(&self) -> Option<bool> {
        self.is_coward
    }
}

















