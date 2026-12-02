use asr::{future::next_tick, Address, Process};

use crate::{
    godot46::{
        find_child_node, get_script_instance, read_canvas_item_visible, read_member_variant_addr,
        read_variant_bool, read_variant_int, read_variant_int_array_mask, read_variant_object,
        resolve_member_indices, SceneTree,
    },
    settings::SplitId,
};

mod ids {
    pub const LOADING_STATE_GAME_SHOWN: i64 = 6;

    pub const DOOR_SKY_MOON: u64 = 1 << 11;
    pub const DOOR_KING_MARKER: u64 = 1 << 14;
    pub const DOOR_STATUE_ORB_BROKEN: u64 = 1 << 22;

    pub const ITEM_MAP: u64 = 1 << 0;
    pub const ITEM_CONCH: u64 = 1 << 1;
    pub const ITEM_BOOK: u64 = 1 << 2;
    pub const ITEM_COMPASS: u64 = 1 << 3;
    pub const ITEM_INSTRUMENT: u64 = 1 << 4;
    pub const ITEM_MARKERS: u64 = 1 << 5;
    pub const ITEM_FRAGMENT_1: u64 = 1 << 6;
    pub const ITEM_FRAGMENT_2: u64 = 1 << 7;
    pub const ITEM_FRAGMENT_3: u64 = 1 << 8;
    pub const ITEM_FRAGMENT_4: u64 = 1 << 9;

    pub const CONSTELLATION_OWL: u64 = 1 << 1;
    pub const CONSTELLATION_WOLF: u64 = 1 << 2;
    pub const CONSTELLATION_RABBIT: u64 = 1 << 3;
    pub const CONSTELLATION_FISH: u64 = 1 << 4;

    pub const SPECIAL_EVENT_CONSTELLATION_FISH: i64 = 4;
    pub const SPECIAL_EVENT_CONSTELLATION_OWL: i64 = 5;
    pub const SPECIAL_EVENT_CONSTELLATION_RABBIT: i64 = 6;
    pub const SPECIAL_EVENT_CONSTELLATION_WOLF: i64 = 7;

    pub const DRAGON_EARTH: u64 = 1 << 1;
    pub const DRAGON_WATER: u64 = 1 << 2;
    pub const DRAGON_SKY: u64 = 1 << 3;

    pub const MELODY_CAVERN: u64 = 1 << 2;
    pub const MELODY_COAST: u64 = 1 << 3;
    pub const MELODY_DEN: u64 = 1 << 4;
    pub const MELODY_CLIFFS: u64 = 1 << 5;

    pub const CHEST_LAB_DOOR: u64 = 1 << 0;
    pub const CHEST_ROCK_REPEL_STONE: u64 = 1 << 1;
    pub const CHEST_SLEEPY_DREAM: u64 = 1 << 2;
    pub const CHEST_WALL_DIAMONDS: u64 = 1 << 3;

    pub const EARTH_TUNDRA: u64 = 1 << 0;
    pub const EARTH_CATACOMBS: u64 = 1 << 1;
    pub const EARTH_SWAMP: u64 = 1 << 2;
    pub const EARTH_FOREST: u64 = 1 << 3;

    pub const TROPHY_CROWN_RELIC: u64 = 1 << 0;
}

#[derive(Copy, Clone, Default)]
pub struct GameSnapshot {
    pub is_in_game: bool,
    pub loading_state: i64,
    pub is_loaded: bool,
    pub screen_fader_is_showing: bool,
    pub intro_cutscene_active: bool,
    pub player_is_in_limbo: bool,
    pub ancient_fragment_visible: Option<bool>,
    pub game_time_ms: i64,
    pub checkpoint: i64,
    pub special_save_event: i64,
    pub solved_constellations: u64,
    pub items_mask: u64,
    pub open_doors_mask: u64,
    pub helped_dragons_mask: u64,
    pub melodies_mask: u64,
    pub book_chests_mask: u64,
    pub earth_runes_mask: u64,
    pub trophies_mask: u64,
}

impl GameSnapshot {
    pub fn in_live_gameplay(self) -> bool {
        self.is_in_game
            && self.is_loaded
            && self.loading_state == ids::LOADING_STATE_GAME_SHOWN
    }

    pub fn can_control_moon(self) -> bool {
        self.in_live_gameplay()
            && self.screen_fader_is_showing
            && !self.intro_cutscene_active
    }

    pub fn is_new_game_intro(self) -> bool {
        self.is_in_game
            && self.intro_cutscene_active
            && self.checkpoint == 0
            && self.special_save_event == 0
            && self.items_mask == 0
            && self.solved_constellations == 0
            && self.game_time_ms < 5_000
    }
}

struct GameStateIndices {
    is_loaded: usize,
    game_time_ms: usize,
    checkpoint: usize,
    special_save_event: usize,
    solved_constellations: usize,
    items: usize,
    open_doors: usize,
    helped_dragons: usize,
    melodies: usize,
    book_chests: usize,
    earth_runes: usize,
    trophies: usize,
}

struct GameGlobalsIndices {
    is_in_game: usize,
    loading_state: usize,
    player: usize,
    in_conversation: usize,
    current_region: usize,
}

pub struct MonomoonGame {
    scene_tree: SceneTree,
    game_state_inst: Address,
    game_globals_inst: Address,
    screen_fader_inst: Address,
    gs_idx: GameStateIndices,
    gg_idx: GameGlobalsIndices,
    sf_is_showing_idx: usize,
    id_set32_data_idx: Option<usize>,
    id_set_unlim_data_idx: Option<usize>,
    player_is_in_limbo_idx: Option<usize>,
    scene_canvas_cache: Option<(Address, usize)>,
}

impl MonomoonGame {
    pub async fn wait_locate(process: &Process, settings: &mut crate::settings::Settings) -> Self {
        loop {
            settings.update();
            if let Some(game) = Self::locate(process) {
                return game;
            }
            next_tick().await;
        }
    }

    pub fn locate(process: &Process) -> Option<Self> {
        let scene_tree = SceneTree::locate(process)?;
        let root = scene_tree.root(process)?;

        let game_state_node = find_child_node(process, root, "GameState")?;
        let game_globals_node = find_child_node(process, root, "GameGlobals")?;
        let screen_fader_node = find_child_node(process, root, "ScreenFader")?;

        let game_state_inst = get_script_instance(process, game_state_node)?;
        let game_globals_inst = get_script_instance(process, game_globals_node)?;
        let screen_fader_inst = get_script_instance(process, screen_fader_node)?;

        let gs_slots = resolve_member_indices(
            process,
            game_state_inst,
            &[
                "is_loaded",
                "game_time_ms",
                "checkpoint",
                "special_save_event",
                "solved_constellations",
                "items",
                "open_doors",
                "helped_dragons",
                "melodies",
                "book_chests",
                "earth_runes",
                "trophies",
            ],
        );

        let gs_idx = GameStateIndices {
            is_loaded: gs_slots[0]?,
            game_time_ms: gs_slots[1]?,
            checkpoint: gs_slots[2]?,
            special_save_event: gs_slots[3]?,
            solved_constellations: gs_slots[4]?,
            items: gs_slots[5]?,
            open_doors: gs_slots[6]?,
            helped_dragons: gs_slots[7]?,
            melodies: gs_slots[8]?,
            book_chests: gs_slots[9]?,
            earth_runes: gs_slots[10]?,
            trophies: gs_slots[11]?,
        };

        let gg_slots = resolve_member_indices(
            process,
            game_globals_inst,
            &[
                "is_in_game",
                "loading_state",
                "player",
                "in_conversation",
                "current_region",
            ],
        );

        let gg_idx = GameGlobalsIndices {
            is_in_game: gg_slots[0]?,
            loading_state: gg_slots[1]?,
            player: gg_slots[2]?,
            in_conversation: gg_slots[3]?,
            current_region: gg_slots[4]?,
        };

        let sf_is_showing_idx =
            resolve_member_indices(process, screen_fader_inst, &["is_showing"])[0]?;

        asr::print_message(
            "Located MONOMOON SceneTree, GameState, GameGlobals, and ScreenFader",
        );

        Some(Self {
            scene_tree,
            game_state_inst,
            game_globals_inst,
            screen_fader_inst,
            gs_idx,
            gg_idx,
            sf_is_showing_idx,
            id_set32_data_idx: None,
            id_set_unlim_data_idx: None,
            player_is_in_limbo_idx: None,
            scene_canvas_cache: None,
        })
    }

    pub fn read_snapshot(&mut self, process: &Process) -> Option<GameSnapshot> {
        let is_in_game = read_bool_member(process, self.game_globals_inst, self.gg_idx.is_in_game)?;
        let loading_state =
            read_int_member(process, self.game_globals_inst, self.gg_idx.loading_state)?;
        let is_loaded = read_bool_member(process, self.game_state_inst, self.gs_idx.is_loaded)?;

        let screen_fader_is_showing =
            read_bool_member(process, self.screen_fader_inst, self.sf_is_showing_idx)?;
        let intro_cutscene_active = self.is_intro_cutscene_active(process).unwrap_or(false);
        let player_is_in_limbo = self.read_player_is_in_limbo(process);
        let ancient_fragment_visible = self.read_ancient_fragment_visible(process);

        let game_time_ms =
            read_int_member(process, self.game_state_inst, self.gs_idx.game_time_ms)?;
        let checkpoint = read_int_member(process, self.game_state_inst, self.gs_idx.checkpoint)?;
        let special_save_event = read_int_member(
            process,
            self.game_state_inst,
            self.gs_idx.special_save_event,
        )?;
        let solved_constellations = read_int_member(
            process,
            self.game_state_inst,
            self.gs_idx.solved_constellations,
        )? as u64;

        let items_mask =
            read_array_mask_member(process, self.game_state_inst, self.gs_idx.items, false)?;
        let open_doors_mask =
            read_array_mask_member(process, self.game_state_inst, self.gs_idx.open_doors, false)?;
        let helped_dragons_mask = read_array_mask_member(
            process,
            self.game_state_inst,
            self.gs_idx.helped_dragons,
            true,
        )?;

        let melodies_mask = read_id_set32_mask(
            process,
            self.game_state_inst,
            self.gs_idx.melodies,
            &mut self.id_set32_data_idx,
        )?;
        let book_chests_mask = read_id_set32_mask(
            process,
            self.game_state_inst,
            self.gs_idx.book_chests,
            &mut self.id_set32_data_idx,
        )?;
        let earth_runes_mask = read_id_set32_mask(
            process,
            self.game_state_inst,
            self.gs_idx.earth_runes,
            &mut self.id_set32_data_idx,
        )?;
        let trophies_mask = read_id_set32_mask(
            process,
            self.game_state_inst,
            self.gs_idx.trophies,
            &mut self.id_set_unlim_data_idx,
        )?;

        Some(GameSnapshot {
            is_in_game,
            loading_state,
            is_loaded,
            screen_fader_is_showing,
            intro_cutscene_active,
            player_is_in_limbo,
            ancient_fragment_visible,
            game_time_ms,
            checkpoint,
            special_save_event,
            solved_constellations,
            items_mask,
            open_doors_mask,
            helped_dragons_mask,
            melodies_mask,
            book_chests_mask,
            earth_runes_mask,
            trophies_mask,
        })
    }

    fn read_player_is_in_limbo(&mut self, process: &Process) -> bool {
        let Some(player_var) =
            read_member_variant_addr(process, self.game_globals_inst, self.gg_idx.player)
        else {
            return false;
        };
        let Some(Some(player_obj)) = read_variant_object(process, player_var) else {
            return false;
        };
        let Some(player_inst) = get_script_instance(process, player_obj) else {
            return false;
        };
        let idx = match self.player_is_in_limbo_idx {
            Some(i) => i,
            None => {
                let Some(resolved) =
                    resolve_member_indices(process, player_inst, &["is_in_limbo"])[0]
                else {
                    return false;
                };
                self.player_is_in_limbo_idx = Some(resolved);
                resolved
            }
        };
        read_bool_member(process, player_inst, idx).unwrap_or(false)
    }

    fn read_ancient_fragment_visible(&self, process: &Process) -> Option<bool> {
        if !read_bool_member(process, self.game_globals_inst, self.gg_idx.in_conversation)
            .unwrap_or(false)
        {
            return None;
        }
        let region_var =
            read_member_variant_addr(process, self.game_globals_inst, self.gg_idx.current_region)?;
        let region_node = read_variant_object(process, region_var)??;
        let conv_node = find_child_node(process, region_node, "AncientConversation")?;
        let frag_node = find_child_node(process, conv_node, "Fragment")?;
        read_canvas_item_visible(process, frag_node)
    }

    fn is_intro_cutscene_active(&mut self, process: &Process) -> Option<bool> {
        let current_scene = self.scene_tree.current_scene(process)?;
        let scene_inst = get_script_instance(process, current_scene)?;
        let canvas_idx = match self.scene_canvas_cache {
            Some((cached_scene, idx)) if cached_scene == current_scene => idx,
            _ => {
                let idx = resolve_member_indices(process, scene_inst, &["canvas"])[0]?;
                self.scene_canvas_cache = Some((current_scene, idx));
                idx
            }
        };
        let canvas_var = read_member_variant_addr(process, scene_inst, canvas_idx)?;
        let canvas_obj = read_variant_object(process, canvas_var)??;
        Some(find_child_node(process, canvas_obj, "IntroCutscene").is_some())
    }
}

fn read_bool_member(process: &Process, inst: Address, index: usize) -> Option<bool> {
    let addr = read_member_variant_addr(process, inst, index)?;
    read_variant_bool(process, addr)
}

fn read_int_member(process: &Process, inst: Address, index: usize) -> Option<i64> {
    let addr = read_member_variant_addr(process, inst, index)?;
    read_variant_int(process, addr)
}

fn read_array_mask_member(
    process: &Process,
    inst: Address,
    index: usize,
    as_shift_bits: bool,
) -> Option<u64> {
    let addr = read_member_variant_addr(process, inst, index)?;
    read_variant_int_array_mask(process, addr, as_shift_bits)
}

fn read_id_set32_mask(
    process: &Process,
    gs_inst: Address,
    member_index: usize,
    cached_data_idx: &mut Option<usize>,
) -> Option<u64> {
    let set_var = read_member_variant_addr(process, gs_inst, member_index)?;
    let Some(set_obj) = read_variant_object(process, set_var)? else {
        return Some(0);
    };
    let set_inst = get_script_instance(process, set_obj)?;
    let data_idx = match *cached_data_idx {
        Some(i) => i,
        None => {
            let resolved = resolve_member_indices(process, set_inst, &["data"])[0]?;
            *cached_data_idx = Some(resolved);
            resolved
        }
    };
    let data_var = read_member_variant_addr(process, set_inst, data_idx)?;
    read_variant_int_array_mask(process, data_var, true)
}

pub fn should_start(prev: &GameSnapshot, curr: &GameSnapshot) -> bool {
    !prev.can_control_moon()
        && curr.can_control_moon()
        && curr.checkpoint == 0
        && curr.special_save_event == 0
        && curr.items_mask == 0
        && curr.solved_constellations == 0
        && curr.game_time_ms < 120_000
}

pub fn should_reset(prev: &GameSnapshot, curr: &GameSnapshot) -> bool {
    !prev.is_new_game_intro() && curr.is_new_game_intro()
}

fn rising_bit(prev: u64, curr: u64, bit: u64) -> bool {
    (prev & bit) == 0 && (curr & bit) != 0
}

fn moon_fragment_absorbed(
    prev: &GameSnapshot,
    curr: &GameSnapshot,
    special_event: i64,
    constellation_bit: u64,
    fragment_item_bit: u64,
) -> bool {
    prev.ancient_fragment_visible == Some(true)
        && curr.ancient_fragment_visible == Some(false)
        && curr.special_save_event == special_event
        && (curr.solved_constellations & constellation_bit) != 0
        && (curr.items_mask & fragment_item_bit) != 0
}

pub fn check_splits(
    prev: &GameSnapshot,
    curr: &GameSnapshot,
    enabled_mask: u64,
    triggered_mask: u64,
) -> u64 {
    if !prev.in_live_gameplay() || !curr.in_live_gameplay() {
        return 0;
    }

    let mut fired = 0u64;
    let mut try_fire = |id: SplitId, cond: bool| {
        let bit = id.bit();
        if cond && (enabled_mask & bit) != 0 && (triggered_mask & bit) == 0 {
            fired |= bit;
        }
    };

    // P0: Category Endings
    try_fire(
        SplitId::EndMoon,
        (curr.open_doors_mask & ids::DOOR_SKY_MOON) != 0
            && (curr.open_doors_mask & ids::DOOR_KING_MARKER) == 0
            && !prev.player_is_in_limbo
            && curr.player_is_in_limbo,
    );
    try_fire(
        SplitId::EndCrown,
        rising_bit(prev.trophies_mask, curr.trophies_mask, ids::TROPHY_CROWN_RELIC),
    );
    try_fire(
        SplitId::EndFullMoon,
        rising_bit(prev.open_doors_mask, curr.open_doors_mask, ids::DOOR_STATUE_ORB_BROKEN),
    );
    try_fire(
        SplitId::EndAny,
        (curr.open_doors_mask & (ids::DOOR_SKY_MOON | ids::DOOR_STATUE_ORB_BROKEN)) != 0
            && prev.player_is_in_limbo
            && !curr.player_is_in_limbo,
    );

    // P1: Core Tools
    try_fire(SplitId::ItemBook, rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_BOOK));
    try_fire(SplitId::ItemMap, rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_MAP));
    try_fire(
        SplitId::ItemLyre,
        rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_INSTRUMENT),
    );
    try_fire(SplitId::ItemConch, rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_CONCH));
    try_fire(
        SplitId::ItemCompass,
        rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_COMPASS),
    );
    try_fire(
        SplitId::ItemMarkers,
        rising_bit(prev.items_mask, curr.items_mask, ids::ITEM_MARKERS),
    );

    // P1: Moon Pieces (Constellations)
    try_fire(
        SplitId::MoonFish,
        moon_fragment_absorbed(
            prev,
            curr,
            ids::SPECIAL_EVENT_CONSTELLATION_FISH,
            ids::CONSTELLATION_FISH,
            ids::ITEM_FRAGMENT_2,
        ),
    );
    try_fire(
        SplitId::MoonRabbit,
        moon_fragment_absorbed(
            prev,
            curr,
            ids::SPECIAL_EVENT_CONSTELLATION_RABBIT,
            ids::CONSTELLATION_RABBIT,
            ids::ITEM_FRAGMENT_3,
        ),
    );
    try_fire(
        SplitId::MoonWolf,
        moon_fragment_absorbed(
            prev,
            curr,
            ids::SPECIAL_EVENT_CONSTELLATION_WOLF,
            ids::CONSTELLATION_WOLF,
            ids::ITEM_FRAGMENT_4,
        ),
    );
    try_fire(
        SplitId::MoonOwl,
        moon_fragment_absorbed(
            prev,
            curr,
            ids::SPECIAL_EVENT_CONSTELLATION_OWL,
            ids::CONSTELLATION_OWL,
            ids::ITEM_FRAGMENT_1,
        ),
    );

    // P1: Dragons
    try_fire(
        SplitId::DragonSky,
        rising_bit(prev.helped_dragons_mask, curr.helped_dragons_mask, ids::DRAGON_SKY),
    );
    try_fire(
        SplitId::DragonWater,
        rising_bit(prev.helped_dragons_mask, curr.helped_dragons_mask, ids::DRAGON_WATER),
    );
    try_fire(
        SplitId::DragonEarth,
        rising_bit(prev.helped_dragons_mask, curr.helped_dragons_mask, ids::DRAGON_EARTH),
    );

    // P1: Fountains (Melodies)
    try_fire(
        SplitId::FountainCoast,
        rising_bit(prev.melodies_mask, curr.melodies_mask, ids::MELODY_COAST),
    );
    try_fire(
        SplitId::FountainDen,
        rising_bit(prev.melodies_mask, curr.melodies_mask, ids::MELODY_DEN),
    );
    try_fire(
        SplitId::FountainCavern,
        rising_bit(prev.melodies_mask, curr.melodies_mask, ids::MELODY_CAVERN),
    );
    try_fire(
        SplitId::FountainCliffs,
        rising_bit(prev.melodies_mask, curr.melodies_mask, ids::MELODY_CLIFFS),
    );

    // P1: Treasures (Book Chests)
    try_fire(
        SplitId::ChestLab,
        rising_bit(prev.book_chests_mask, curr.book_chests_mask, ids::CHEST_LAB_DOOR),
    );
    try_fire(
        SplitId::ChestWall,
        rising_bit(prev.book_chests_mask, curr.book_chests_mask, ids::CHEST_WALL_DIAMONDS),
    );
    try_fire(
        SplitId::ChestSleepy,
        rising_bit(prev.book_chests_mask, curr.book_chests_mask, ids::CHEST_SLEEPY_DREAM),
    );
    try_fire(
        SplitId::ChestRock,
        rising_bit(prev.book_chests_mask, curr.book_chests_mask, ids::CHEST_ROCK_REPEL_STONE),
    );

    // P1: Plants (Earth Runes)
    try_fire(
        SplitId::PlantCatacombs,
        rising_bit(prev.earth_runes_mask, curr.earth_runes_mask, ids::EARTH_CATACOMBS),
    );
    try_fire(
        SplitId::PlantSwamp,
        rising_bit(prev.earth_runes_mask, curr.earth_runes_mask, ids::EARTH_SWAMP),
    );
    try_fire(
        SplitId::PlantTundra,
        rising_bit(prev.earth_runes_mask, curr.earth_runes_mask, ids::EARTH_TUNDRA),
    );
    try_fire(
        SplitId::PlantForest,
        rising_bit(prev.earth_runes_mask, curr.earth_runes_mask, ids::EARTH_FOREST),
    );

    fired
}
