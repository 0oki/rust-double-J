//

struct Entity {
    x : u16 ,
    y : u16 ,
    health : u16 ,
    name : str ,
}

struct Npc {
    is_coward : bool ,
    is_friendly : bool ,
    drops : vec<Object> ,

}