use std::io::Write;

use wincode::*;

#[derive(SchemaWrite, SchemaRead)]
pub enum Followers {
    You,
    Safe,
}

#[derive(SchemaWrite, SchemaRead)]
pub struct Save {
    pub name: String,
    pub map_path: String,
    pub time: String,
    pub follower: Option<String>,
    pub lvl: u8,
    pub g: u16,
    pub monster_killed: u16,
    pub monster_spared: u16,
    pub items: Vec<Item>,
    pub weapon: u8,
}

impl Save {
    fn save_path() -> std::io::Result<std::path::PathBuf> {
        let base = dirs::data_local_dir().ok_or(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Could not find data directory",
        ))?;

        let dir = base.join("uwuterm");
        std::fs::create_dir_all(&dir)?;

        Ok(dir.join("save.bin"))
    }

    pub fn create_world(name: String) -> std::io::Result<()> {
        let base = Save::save_path()?;
        let mut save_file = std::fs::File::create(base)?;
        let default_world = Save {
            name,
            map_path: "1.0".to_string(),
            time: "00:00".to_string(),
            follower: None,
            lvl: 1,
            g: 0,
            monster_killed: 0,
            monster_spared: 0,
            items: Vec::new(),
            weapon: 1,
        };
        save_file.write_all(&wincode::serialize(&default_world).unwrap())?;
        Ok(())
    }

    pub fn save_exist() -> bool {
        let base = dirs::data_local_dir().ok_or(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Could not find data directory",
        ));
        let base = match base {
            Ok(v) => v,
            _ => return false,
        };
        let dir = base.join("uwuterm").join("save.bin");
        let save = std::fs::read(dir);
        save.is_ok()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::save_path()?;
        let mut save_file = std::fs::File::create(path)?;
        save_file.write_all(&wincode::serialize(self).unwrap())?;
        Ok(())
    }

    pub fn load() -> std::io::Result<Self> {
        let path = Save::save_path()?;
        let save_file = std::fs::read(path)?;
        let save: Save = wincode::deserialize(save_file.as_ref()).unwrap();
        Ok(save)
    }
}

#[derive(SchemaWrite, SchemaRead)]
pub struct ItemEffects {
    pub health: i8,
    pub armor: i8,
    pub damage: i8,
}

#[derive(SchemaWrite, SchemaRead)]
pub enum WeaponPatern {
    SingleHit,
}

#[derive(SchemaWrite, SchemaRead)]
pub struct WeaponData {
    pub atk: u8,
    pub patern: WeaponPatern,
}

#[derive(SchemaWrite, SchemaRead)]
pub enum ItemKind {
    Consumeable,
    Weapon(WeaponData),
}

#[derive(SchemaWrite, SchemaRead)]
pub struct ItemMeta<'a> {
    pub name: &'a str,
    pub description: &'a str,
    pub effects: ItemEffects,
    pub kind: ItemKind,
}

#[derive(SchemaWrite, SchemaRead)]
pub enum Item {
    Bandage,
    MonsterCandy,
    SpiderDonut,
    SpiderCider,
    ButterscotchPie,
    Stick,
    ToyKnife,
    HackerCertifiCAT,
}

impl Item {
    //pub fn from_nompurr(nompurr: u8) -> Item {
    //    match nompurr {
    //        0 => Self::Bandage,
    //        1 => Self::MonsterCandy,
    //        2 => Self::SpiderDonut,
    //        3 => Self::SpiderCider,
    //        4 => Self::Stick,
    //        5 => Self::ToyKnife,
    //        _ => Self::HackerCertifiCAT,
    //    }
    //}
    //
    //pub fn to_nompurr(&self) -> u8 {
    //    match self {
    //        Item::Bandage => 0,
    //        Item::MonsterCandy => 1,
    //        Item::SpiderDonut => 2,
    //        Item::SpiderCider => 3,
    //        Item::Stick => 4,
    //        Item::ToyKnife => 5,
    //        _ => 67,
    //    }
    //}

    pub fn meta(&self) -> ItemMeta<'_> {
        match self {
            Item::Bandage => ItemMeta {
                name: "Bandage",
                description: "It has already been used several times.",
                effects: ItemEffects {
                    health: 10,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
            Item::MonsterCandy => ItemMeta {
                name: "Monster Candy",
                description: "Has a distinct, non-licorice flavor.",
                effects: ItemEffects {
                    health: 10,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
            Item::SpiderDonut => ItemMeta {
                name: "Spider Donut",
                description: "A donut made with Spider Cider in the batter.",
                effects: ItemEffects {
                    health: 12,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
            Item::SpiderCider => ItemMeta {
                name: "Spider Cider",
                description: "Made with whole spiders, not just the juice.",
                effects: ItemEffects {
                    health: 24,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
            Item::ButterscotchPie => ItemMeta {
                name: "Butterscotch Pie",
                description: "Butterscotch-cinnamon pie, one slice.",
                effects: ItemEffects {
                    health: 126,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
            Item::Stick => ItemMeta {
                name: "Stick",
                description: "Its bark is worse than its bite.",
                effects: ItemEffects {
                    health: 0,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Weapon(WeaponData {
                    atk: 0,
                    patern: WeaponPatern::SingleHit,
                }),
            },
            Item::ToyKnife => ItemMeta {
                name: "Toy Knife",
                description: "Made of plastic. A rarity nowadays.",
                effects: ItemEffects {
                    health: 0,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Weapon(WeaponData {
                    atk: 3,
                    patern: WeaponPatern::SingleHit,
                }),
            },
            Item::HackerCertifiCAT => ItemMeta {
                name: "Certifi-CAT",
                description: r#"A Certifi-Cat made of furr. How did it arrived here ?"#,
                effects: ItemEffects {
                    health: -2,
                    armor: 0,
                    damage: 0,
                },
                kind: ItemKind::Consumeable,
            },
        }
    }
}
