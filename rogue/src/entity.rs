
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
    crit_chance: usize,
    price: usize,
    effects: Vec<Effects>, //effets appliqués par l'objet sur sa cible
}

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

struct Armor{
    name: String,
    armor_type: Armor_type,
    defence: usize,
    effects: Vec<Effect>,
    price: usize
}

impl Armor{
    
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

struct Entity {
    x: usize,
    y: usize,
    defence: usize, //défence de base plus celle de l'armure
    damage: usize, //dégats de base plus ceux de l'arme active
    effects: Vec<Effect>,
    weapon_inventory: Vec<Weapon>,
    armor_inventory: Vec<Armor>,
    held_weapon: Weapon,
    wore_armor: [Armor, 6]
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

















