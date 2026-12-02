use asr::settings::{gui, Map};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SplitId {
    // P0: Category Endings
    EndMoon = 0,
    EndCrown = 1,
    EndFullMoon = 2,
    EndAny = 3,

    // P1: Core Tools
    ItemBook = 4,
    ItemMap = 5,
    ItemLyre = 6,
    ItemConch = 7,
    ItemCompass = 8,
    ItemMarkers = 9,

    // P1: Moon Pieces (Constellations)
    MoonFish = 10,
    MoonRabbit = 11,
    MoonWolf = 12,
    MoonOwl = 13,

    // P1: Dragons
    DragonSky = 14,
    DragonWater = 15,
    DragonEarth = 16,

    // P1: Fountains (Melodies)
    FountainCoast = 17,
    FountainDen = 18,
    FountainCavern = 19,
    FountainCliffs = 20,

    // P1: Treasures (Book Chests)
    ChestLab = 21,
    ChestWall = 22,
    ChestSleepy = 23,
    ChestRock = 24,

    // P1: Plants (Earth Runes)
    PlantCatacombs = 25,
    PlantSwamp = 26,
    PlantTundra = 27,
    PlantForest = 28,
}

impl SplitId {
    pub const fn bit(self) -> u64 {
        1u64 << (self as u8)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SplitGroup {
    Endings,
    Tools,
    MoonPieces,
    Dragons,
    Fountains,
    Treasures,
    Plants,
}

pub struct SplitDef {
    pub id: SplitId,
    pub key: &'static str,
    pub default: bool,
    pub group: SplitGroup,
    pub label: &'static str,
}

pub const ALL_SPLITS: &[SplitDef] = &[
    // P0: Category Endings
    SplitDef {
        id: SplitId::EndMoon,
        key: "end_moon",
        default: true,
        group: SplitGroup::Endings,
        label: "Moon% — Moon Cutscene Finished",
    },
    SplitDef {
        id: SplitId::EndCrown,
        key: "end_crown",
        default: false,
        group: SplitGroup::Endings,
        label: "Crown% — Picked up Crown Relic",
    },
    SplitDef {
        id: SplitId::EndFullMoon,
        key: "end_full_moon",
        default: false,
        group: SplitGroup::Endings,
        label: "Full Moon% / 100% — True Ending Cutscene Started",
    },
    SplitDef {
        id: SplitId::EndAny,
        key: "end_any",
        default: false,
        group: SplitGroup::Endings,
        label: "Any% — Returned to Map After Credits",
    },
    // P1: Core Tools
    SplitDef {
        id: SplitId::ItemBook,
        key: "item_book",
        default: false,
        group: SplitGroup::Tools,
        label: "Tome (Book)",
    },
    SplitDef {
        id: SplitId::ItemMap,
        key: "item_map",
        default: false,
        group: SplitGroup::Tools,
        label: "Map",
    },
    SplitDef {
        id: SplitId::ItemLyre,
        key: "item_lyre",
        default: false,
        group: SplitGroup::Tools,
        label: "Lyre (Instrument)",
    },
    SplitDef {
        id: SplitId::ItemConch,
        key: "item_conch",
        default: false,
        group: SplitGroup::Tools,
        label: "Conch",
    },
    SplitDef {
        id: SplitId::ItemCompass,
        key: "item_compass",
        default: false,
        group: SplitGroup::Tools,
        label: "Compass",
    },
    SplitDef {
        id: SplitId::ItemMarkers,
        key: "item_markers",
        default: false,
        group: SplitGroup::Tools,
        label: "Map Markers",
    },
    // P1: Moon Pieces (Constellations)
    SplitDef {
        id: SplitId::MoonFish,
        key: "moon_fish",
        default: true,
        group: SplitGroup::MoonPieces,
        label: "Fish (Moon Piece)",
    },
    SplitDef {
        id: SplitId::MoonRabbit,
        key: "moon_rabbit",
        default: true,
        group: SplitGroup::MoonPieces,
        label: "Rabbit (Moon Piece)",
    },
    SplitDef {
        id: SplitId::MoonWolf,
        key: "moon_wolf",
        default: true,
        group: SplitGroup::MoonPieces,
        label: "Wolf (Moon Piece)",
    },
    SplitDef {
        id: SplitId::MoonOwl,
        key: "moon_owl",
        default: true,
        group: SplitGroup::MoonPieces,
        label: "Bird / Owl (Moon Piece)",
    },
    // P1: Dragons
    SplitDef {
        id: SplitId::DragonSky,
        key: "dragon_sky",
        default: false,
        group: SplitGroup::Dragons,
        label: "Sky Dragon (Tower)",
    },
    SplitDef {
        id: SplitId::DragonWater,
        key: "dragon_water",
        default: false,
        group: SplitGroup::Dragons,
        label: "Water Dragon (Ocean)",
    },
    SplitDef {
        id: SplitId::DragonEarth,
        key: "dragon_earth",
        default: false,
        group: SplitGroup::Dragons,
        label: "Earth Dragon (Forest)",
    },
    // P1: Fountains (Melodies)
    SplitDef {
        id: SplitId::FountainCoast,
        key: "fountain_coast",
        default: false,
        group: SplitGroup::Fountains,
        label: "Coast Fountain (Ocean)",
    },
    SplitDef {
        id: SplitId::FountainDen,
        key: "fountain_den",
        default: false,
        group: SplitGroup::Fountains,
        label: "Den Fountain (Capybara)",
    },
    SplitDef {
        id: SplitId::FountainCavern,
        key: "fountain_cavern",
        default: false,
        group: SplitGroup::Fountains,
        label: "Cavern Fountain (Blue / Dirt)",
    },
    SplitDef {
        id: SplitId::FountainCliffs,
        key: "fountain_cliffs",
        default: false,
        group: SplitGroup::Fountains,
        label: "Cliffs Fountain",
    },
    // P1: Treasures (Book Chests)
    SplitDef {
        id: SplitId::ChestLab,
        key: "chest_lab",
        default: false,
        group: SplitGroup::Treasures,
        label: "Lab Treasure (Door)",
    },
    SplitDef {
        id: SplitId::ChestWall,
        key: "chest_wall",
        default: false,
        group: SplitGroup::Treasures,
        label: "Wall Treasure (Diamonds Wall)",
    },
    SplitDef {
        id: SplitId::ChestSleepy,
        key: "chest_sleepy",
        default: false,
        group: SplitGroup::Treasures,
        label: "Sleepy Treasure (Dream)",
    },
    SplitDef {
        id: SplitId::ChestRock,
        key: "chest_rock",
        default: false,
        group: SplitGroup::Treasures,
        label: "Rock Treasure (Repel Stone)",
    },
    // P1: Plants (Earth Runes)
    SplitDef {
        id: SplitId::PlantCatacombs,
        key: "plant_catacombs",
        default: false,
        group: SplitGroup::Plants,
        label: "Catacombs Pot",
    },
    SplitDef {
        id: SplitId::PlantSwamp,
        key: "plant_swamp",
        default: false,
        group: SplitGroup::Plants,
        label: "Swamp Pot",
    },
    SplitDef {
        id: SplitId::PlantTundra,
        key: "plant_tundra",
        default: false,
        group: SplitGroup::Plants,
        label: "Tundra / Hill Pot",
    },
    SplitDef {
        id: SplitId::PlantForest,
        key: "plant_forest",
        default: false,
        group: SplitGroup::Plants,
        label: "Forest Pot",
    },
];

struct GroupHeader {
    group: SplitGroup,
    key: &'static str,
    label: &'static str,
}

const GROUPS: &[GroupHeader] = &[
    GroupHeader {
        group: SplitGroup::Endings,
        key: "_grp_endings",
        label: "Category Endings",
    },
    GroupHeader {
        group: SplitGroup::Tools,
        key: "_grp_tools",
        label: "Core Tools",
    },
    GroupHeader {
        group: SplitGroup::MoonPieces,
        key: "_grp_moon_pieces",
        label: "Moon Pieces (Constellations)",
    },
    GroupHeader {
        group: SplitGroup::Dragons,
        key: "_grp_dragons",
        label: "Dragons",
    },
    GroupHeader {
        group: SplitGroup::Fountains,
        key: "_grp_fountains",
        label: "Fountains (Melodies)",
    },
    GroupHeader {
        group: SplitGroup::Treasures,
        key: "_grp_treasures",
        label: "Treasures (Book Chests)",
    },
    GroupHeader {
        group: SplitGroup::Plants,
        key: "_grp_plants",
        label: "Plants (Earth Runes)",
    },
];

pub struct Settings {
    pub auto_start: bool,
    pub auto_reset: bool,
    pub enabled_splits: u64,
}

impl Settings {
    pub fn register() -> Self {
        gui::add_title(
            "_version",
            concat!("LiveSplit.MONOMOON v", env!("CARGO_PKG_VERSION")),
            0,
        );
        gui::add_title("_grp_general", "General", 0);
        let auto_start = gui::add_bool(
            "auto_start",
            "Auto Start (New Game on gaining moon control)",
            true,
        );
        let auto_reset = gui::add_bool(
            "auto_reset_new_game",
            "Auto Reset (Starting a New Game)",
            false,
        );

        let mut enabled_splits = 0u64;
        for grp in GROUPS {
            gui::add_title(grp.key, grp.label, 1);
            for split in ALL_SPLITS.iter().filter(|s| s.group == grp.group) {
                let enabled = gui::add_bool(split.key, split.label, split.default);
                if enabled {
                    enabled_splits |= split.id.bit();
                }
            }
        }

        Self {
            auto_start,
            auto_reset,
            enabled_splits,
        }
    }

    pub fn update(&mut self) {
        let map = Map::load();
        self.auto_start = read_bool(&map, "auto_start", true);
        self.auto_reset = read_bool(&map, "auto_reset_new_game", false);

        let mut mask = 0u64;
        for split in ALL_SPLITS {
            if read_bool(&map, split.key, split.default) {
                mask |= split.id.bit();
            }
        }
        self.enabled_splits = mask;
    }
}

fn read_bool(map: &Map, key: &str, default: bool) -> bool {
    map.get(key).and_then(|v| v.get_bool()).unwrap_or(default)
}
