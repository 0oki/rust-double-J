
enum Weapon {
    Sword, Wand, Bow, 
}

enum Effect {
    Fire, Cold, Poison, Aura,
}

enum Class {
    Player, Cockroach, Rat, Dust_cloud, Picheur, Straaleur, Bencheur, Marie_christine, Squeleton, Kataphile, Gardien, Maid, 
}

struct Object {
    name: String,
    weapon_type: Weapon,
    range: usize,
    damage: usize,
    crit_chance: usize,
    price: usize,
    effects: Vec<Effects>, //effets appliqués par l'objet sur sa cible
}

impl Object {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn weapon_type(&self) -> &Weapon {
        &self.weapon_type
    }

    pub fn range(&self) -> usize {
        self.range
    }

    pub fn damage(&self) -> usize {
        self.damage
    }

    pub fn crit_chance(&self) -> usize {
        self.crit_chance
    }

    pub fn price(&self) -> usize {
        self.price
    }

    pub fn effects(&self) -> &[Effects] {
        &self.effects
    }
}

struct Entity {
    x: usize,
    y: usize,
    defence: usize,
    base_damage: usize, //dégats qui seraient donnés si la cible était sans défence
    effects: Vec<Effect>,
    health: usize,
    class: Class,

    //uniquement pour le joueur
    name: Option<String>,

    //uniquement pour les npc
    is_friendly: Option<bool>,
    is_coward: Option<bool>,
}

impl Entity {
    pub fn x(&self) -> usize {
        self.x
    }

    pub fn y(&self) -> usize {
        self.y
    }

    pub fn defence(&self) -> usize {
        self.defence
    }

    pub fn base_damage(&self) -> usize {
        self.base_damage
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn health(&self) -> usize {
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

















