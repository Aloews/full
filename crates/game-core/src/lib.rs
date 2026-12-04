use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use thiserror::Error;

pub const BOARD_SIZE: usize = 3;
pub const LINES: [[(usize, usize); 3]; 8] = [
    [(0, 0), (0, 1), (0, 2)],
    [(1, 0), (1, 1), (1, 2)],
    [(2, 0), (2, 1), (2, 2)],
    [(0, 0), (1, 0), (2, 0)],
    [(0, 1), (1, 1), (2, 1)],
    [(0, 2), (1, 2), (2, 2)],
    [(0, 0), (1, 1), (2, 2)],
    [(0, 2), (1, 1), (2, 0)],
];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum UnitClass {
    #[serde(alias = "warrior")]
    Guardian,
    Archer,
    Mage,
    #[serde(alias = "spearman")]
    Cleric,
    #[serde(alias = "duelist")]
    Rogue,
    #[serde(alias = "cavalry")]
    Beast,
}

impl UnitClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Guardian => "Guardian",
            Self::Archer => "Archer",
            Self::Mage => "Mage",
            Self::Cleric => "Cleric",
            Self::Rogue => "Rogue",
            Self::Beast => "Beast",
        }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Guardian => "🛡️",
            Self::Archer => "🏹",
            Self::Mage => "🔮",
            Self::Cleric => "✨",
            Self::Rogue => "🗡️",
            Self::Beast => "🐺",
        }
    }
    fn base_stats(self) -> (u32, u32) {
        match self {
            Self::Guardian => (5, 23),
            Self::Archer => (10, 10),
            Self::Mage => (12, 9),
            Self::Cleric => (6, 18),
            Self::Rogue => (9, 12),
            Self::Beast => (8, 17),
        }
    }
    fn imprint(self) -> &'static str {
        match self {
            Self::Guardian => "Fortify",
            Self::Archer => "Pierce",
            Self::Mage => "Spellpower",
            Self::Cleric => "Mending",
            Self::Rogue => "Critical",
            Self::Beast => "Fury",
        }
    }
    fn promotions(self) -> [&'static str; 2] {
        match self {
            Self::Guardian => ["Warden", "Bulwark"],
            Self::Archer => ["Crossbowman", "Pathfinder"],
            Self::Mage => ["Stormcaller", "Arcanist"],
            Self::Cleric => ["Templar", "Oracle"],
            Self::Rogue => ["Duelist", "Trickster"],
            Self::Beast => ["Ravager", "Dire Beast"],
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PromotionNode {
    Warden,
    Bulwark,
    Crossbowman,
    Pathfinder,
    Stormcaller,
    Arcanist,
    Templar,
    Oracle,
    Duelist,
    Trickster,
    Ravager,
    DireBeast,
    Vanguard,
    Sentinel,
    Aegis,
    Stonewall,
    Deadeye,
    Ballista,
    Windrunner,
    Trailblazer,
    Tempest,
    Starcaller,
    Runesmith,
    Spellweaver,
    Paladin,
    Lifebinder,
    Seer,
    Prophet,
    Assassin,
    Shadowstep,
    Phantom,
    Saboteur,
    Behemoth,
    Packlord,
    Stalker,
    Alpha,
}

impl PromotionNode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Warden => "Warden",
            Self::Bulwark => "Bulwark",
            Self::Crossbowman => "Crossbowman",
            Self::Pathfinder => "Pathfinder",
            Self::Stormcaller => "Stormcaller",
            Self::Arcanist => "Arcanist",
            Self::Templar => "Templar",
            Self::Oracle => "Oracle",
            Self::Duelist => "Duelist",
            Self::Trickster => "Trickster",
            Self::Ravager => "Ravager",
            Self::DireBeast => "Dire Beast",
            Self::Vanguard => "Vanguard",
            Self::Sentinel => "Sentinel",
            Self::Aegis => "Aegis",
            Self::Stonewall => "Stonewall",
            Self::Deadeye => "Deadeye",
            Self::Ballista => "Ballista",
            Self::Windrunner => "Windrunner",
            Self::Trailblazer => "Trailblazer",
            Self::Tempest => "Tempest",
            Self::Starcaller => "Starcaller",
            Self::Runesmith => "Runesmith",
            Self::Spellweaver => "Spellweaver",
            Self::Paladin => "Paladin",
            Self::Lifebinder => "Lifebinder",
            Self::Seer => "Seer",
            Self::Prophet => "Prophet",
            Self::Assassin => "Assassin",
            Self::Shadowstep => "Shadowstep",
            Self::Phantom => "Phantom",
            Self::Saboteur => "Saboteur",
            Self::Behemoth => "Behemoth",
            Self::Packlord => "Packlord",
            Self::Stalker => "Stalker",
            Self::Alpha => "Alpha",
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        ALL_PROMOTION_NODES
            .iter()
            .copied()
            .find(|node| node.label() == label)
    }
}

const ALL_PROMOTION_NODES: [PromotionNode; 36] = [
    PromotionNode::Warden,
    PromotionNode::Bulwark,
    PromotionNode::Crossbowman,
    PromotionNode::Pathfinder,
    PromotionNode::Stormcaller,
    PromotionNode::Arcanist,
    PromotionNode::Templar,
    PromotionNode::Oracle,
    PromotionNode::Duelist,
    PromotionNode::Trickster,
    PromotionNode::Ravager,
    PromotionNode::DireBeast,
    PromotionNode::Vanguard,
    PromotionNode::Sentinel,
    PromotionNode::Aegis,
    PromotionNode::Stonewall,
    PromotionNode::Deadeye,
    PromotionNode::Ballista,
    PromotionNode::Windrunner,
    PromotionNode::Trailblazer,
    PromotionNode::Tempest,
    PromotionNode::Starcaller,
    PromotionNode::Runesmith,
    PromotionNode::Spellweaver,
    PromotionNode::Paladin,
    PromotionNode::Lifebinder,
    PromotionNode::Seer,
    PromotionNode::Prophet,
    PromotionNode::Assassin,
    PromotionNode::Shadowstep,
    PromotionNode::Phantom,
    PromotionNode::Saboteur,
    PromotionNode::Behemoth,
    PromotionNode::Packlord,
    PromotionNode::Stalker,
    PromotionNode::Alpha,
];

fn first_promotion_choices(class: UnitClass) -> [PromotionNode; 2] {
    match class {
        UnitClass::Guardian => [PromotionNode::Warden, PromotionNode::Bulwark],
        UnitClass::Archer => [PromotionNode::Crossbowman, PromotionNode::Pathfinder],
        UnitClass::Mage => [PromotionNode::Stormcaller, PromotionNode::Arcanist],
        UnitClass::Cleric => [PromotionNode::Templar, PromotionNode::Oracle],
        UnitClass::Rogue => [PromotionNode::Duelist, PromotionNode::Trickster],
        UnitClass::Beast => [PromotionNode::Ravager, PromotionNode::DireBeast],
    }
}

fn second_promotion_choices(parent: PromotionNode) -> Option<[PromotionNode; 2]> {
    Some(match parent {
        PromotionNode::Warden => [PromotionNode::Vanguard, PromotionNode::Sentinel],
        PromotionNode::Bulwark => [PromotionNode::Aegis, PromotionNode::Stonewall],
        PromotionNode::Crossbowman => [PromotionNode::Deadeye, PromotionNode::Ballista],
        PromotionNode::Pathfinder => [PromotionNode::Windrunner, PromotionNode::Trailblazer],
        PromotionNode::Stormcaller => [PromotionNode::Tempest, PromotionNode::Starcaller],
        PromotionNode::Arcanist => [PromotionNode::Runesmith, PromotionNode::Spellweaver],
        PromotionNode::Templar => [PromotionNode::Paladin, PromotionNode::Lifebinder],
        PromotionNode::Oracle => [PromotionNode::Seer, PromotionNode::Prophet],
        PromotionNode::Duelist => [PromotionNode::Assassin, PromotionNode::Shadowstep],
        PromotionNode::Trickster => [PromotionNode::Phantom, PromotionNode::Saboteur],
        PromotionNode::Ravager => [PromotionNode::Behemoth, PromotionNode::Alpha],
        PromotionNode::DireBeast => [PromotionNode::Stalker, PromotionNode::Packlord],
        _ => return None,
    })
}

fn promotion_options_for(unit: &Unit) -> Option<[PromotionNode; 2]> {
    match unit.promotion_path.as_slice() {
        [] if unit.absorb_level >= 5 => Some(first_promotion_choices(unit.class)),
        [parent] if unit.absorb_level >= 12 => second_promotion_choices(*parent),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunPhase {
    Preparation,
    Intermission,
    Lost,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnitTrait {
    Brutal,
    Swift,
    Stout,
    Guarded,
}

impl UnitTrait {
    pub fn label(self) -> &'static str {
        match self {
            Self::Brutal => "Brutal",
            Self::Swift => "Swift",
            Self::Stout => "Stout",
            Self::Guarded => "Guarded",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Brutal => "+2 attack damage",
            Self::Swift => "+2 initiative",
            Self::Stout => "+3 maximum health",
            Self::Guarded => "-1 damage received",
        }
    }

    fn from_roll(roll: u32) -> Self {
        match roll % 4 {
            0 => Self::Brutal,
            1 => Self::Swift,
            2 => Self::Stout,
            _ => Self::Guarded,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnitImprint {
    Fortify,
    Pierce,
    Spellpower,
    Mending,
    Critical,
    Fury,
}

impl UnitImprint {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fortify => "Fortify",
            Self::Pierce => "Pierce",
            Self::Spellpower => "Spellpower",
            Self::Mending => "Mending",
            Self::Critical => "Critical",
            Self::Fury => "Fury",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Fortify => "-1 damage received",
            Self::Pierce => "+1 primary attack damage",
            Self::Spellpower => "+2 spell splash damage",
            Self::Mending => "+1 healing",
            Self::Critical => "+1 attack damage every 3rd tick",
            Self::Fury => "+1 attack damage against healthy targets",
        }
    }

    fn from_class(class: UnitClass) -> Self {
        match class {
            UnitClass::Guardian => Self::Fortify,
            UnitClass::Archer => Self::Pierce,
            UnitClass::Mage => Self::Spellpower,
            UnitClass::Cleric => Self::Mending,
            UnitClass::Rogue => Self::Critical,
            UnitClass::Beast => Self::Fury,
        }
    }

    fn from_legacy_name(name: &str) -> Option<Self> {
        match name {
            "Fortify" => Some(Self::Fortify),
            "Pierce" => Some(Self::Pierce),
            "Spellpower" => Some(Self::Spellpower),
            "Mending" => Some(Self::Mending),
            "Critical" => Some(Self::Critical),
            "Fury" => Some(Self::Fury),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnitImprintSlot {
    pub kind: UnitImprint,
    pub rank: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Unit {
    pub id: u64,
    pub class: UnitClass,
    pub level: u16,
    pub absorb_level: u16,
    pub attack: u32,
    pub health: u32,
    #[serde(default)]
    pub current_health: Option<u32>,
    pub imprint: Option<String>,
    #[serde(default)]
    pub traits: Vec<UnitTrait>,
    #[serde(default)]
    pub imprints: Vec<UnitImprintSlot>,
    pub promotion: Option<String>,
    #[serde(default)]
    pub promotion_path: Vec<PromotionNode>,
    pub pending_promotion: bool,
    pub promotion_options: [String; 2],
    pub locked: bool,
    #[serde(flatten, default)]
    legacy_fields: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineWin {
    pub line: usize,
    pub class: UnitClass,
    pub unit_id: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpinReport {
    pub cost: u32,
    pub board: [[UnitClass; BOARD_SIZE]; BOARD_SIZE],
    pub wins: Vec<LineWin>,
    pub jackpot: bool,
    pub gold_awarded: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FormationPosition {
    pub row: u8,
    pub lane: u8,
}

impl Default for FormationPosition {
    fn default() -> Self {
        Self { row: 0, lane: 1 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CombatantSnapshot {
    pub id: u64,
    pub name: String,
    pub class: Option<UnitClass>,
    pub max_health: u32,
    pub current_health: u32,
    pub boss: bool,
    #[serde(default)]
    pub position: Option<FormationPosition>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BattleReport {
    pub wave: u32,
    pub boss: bool,
    pub army_power: u32,
    pub enemy_power: u32,
    pub victory: bool,
    pub damage_taken: u32,
    pub gold_awarded: u32,
    #[serde(default)]
    pub rounds: u32,
    #[serde(default)]
    pub events: Vec<BattleEvent>,
    #[serde(default)]
    pub route: Option<RouteNodeKind>,
    #[serde(default)]
    pub allies: Vec<CombatantSnapshot>,
    #[serde(default)]
    pub enemies: Vec<CombatantSnapshot>,
    #[serde(flatten, default)]
    legacy_fields: BTreeMap<String, Value>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BattleEventKind {
    #[serde(alias = "attack")]
    Attack,
    #[serde(alias = "move")]
    Move,
    #[serde(alias = "critical")]
    Critical,
    #[serde(alias = "leak")]
    Leak,
    #[serde(alias = "ability")]
    Ability,
    AllyAttack,
    EnemyAttack,
    AllyDefeated,
    EnemyDefeated,
    UnitHealed,
    BossTelegraph,
    BattleEnded,
}

fn null_u64_as_zero<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<u64>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BattleEvent {
    pub tick: u32,
    pub kind: BattleEventKind,
    #[serde(default)]
    pub actor_id: u64,
    #[serde(default, deserialize_with = "null_u64_as_zero")]
    pub target_id: u64,
    #[serde(default)]
    pub actor: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub amount: u32,
    #[serde(default)]
    pub remaining_health: u32,
    #[serde(flatten, default)]
    legacy_fields: BTreeMap<String, Value>,
}

#[derive(Clone, Debug)]
struct Combatant {
    id: u64,
    name: String,
    class: Option<UnitClass>,
    position: FormationPosition,
    traits: Vec<UnitTrait>,
    imprints: Vec<UnitImprintSlot>,
    attack: u32,
    max_health: u32,
    current_health: u32,
    initiative: u8,
    boss: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoreKind {
    Fortune,
    Might,
    Command,
}

impl CoreKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fortune => "Fortune Core",
            Self::Might => "Might Core",
            Self::Command => "Command Core",
        }
    }
    pub fn effect(self) -> &'static str {
        match self {
            Self::Fortune => "+15% battle gold",
            Self::Might => "+12% army power",
            Self::Command => "+1 unit capacity",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    SharpeningStone,
    VitalityCharm,
    HealingPotion,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::SharpeningStone => "Sharpening Stone",
            Self::VitalityCharm => "Vitality Charm",
            Self::HealingPotion => "Healing Potion",
        }
    }
    pub fn cost(self) -> u32 {
        match self {
            Self::SharpeningStone => 100,
            Self::VitalityCharm => 100,
            Self::HealingPotion => 75,
        }
    }
}

pub fn item_prices() -> [u32; 3] {
    [
        ItemKind::SharpeningStone.cost(),
        ItemKind::VitalityCharm.cost(),
        ItemKind::HealingPotion.cost(),
    ]
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JourneyEventKind {
    LostCache,
    MoonwellShrine,
    TravellingMerchant,
    WoundedRanger,
    BanditAmbush,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JourneyChoice {
    pub label: String,
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JourneyEvent {
    pub id: String,
    pub wave: u32,
    pub kind: JourneyEventKind,
    pub title: String,
    pub description: String,
    pub choices: Vec<JourneyChoice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JourneyEventResolution {
    pub event_id: String,
    pub choice_index: usize,
    pub outcome: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RouteNodeKind {
    Battle,
    Rest,
    Merchant,
    Elite,
    BossGate,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteOption {
    pub id: String,
    pub kind: RouteNodeKind,
    pub title: String,
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteResolution {
    pub wave: u32,
    pub kind: RouteNodeKind,
    pub outcome: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameState {
    pub run_id: String,
    pub seed: u64,
    pub wave: u32,
    pub phase: RunPhase,
    pub gold: u32,
    pub hearts: u8,
    pub unit_limit: usize,
    pub spins_remaining: u8,
    pub spins_used: u8,
    pub next_spin_cost: u32,
    pub shop_prices: [u32; 3],
    pub ruleset_version: u32,
    pub nudge_available: bool,
    pub board: [[UnitClass; BOARD_SIZE]; BOARD_SIZE],
    pub units: Vec<Unit>,
    pub cores: Vec<CoreKind>,
    pub items: Vec<ItemKind>,
    pub last_spin: Option<SpinReport>,
    pub last_battle: Option<BattleReport>,
    #[serde(default)]
    pub pending_event: Option<JourneyEvent>,
    #[serde(default)]
    pub event_history: Vec<JourneyEventResolution>,
    #[serde(default)]
    pub pending_route: Option<Vec<RouteOption>>,
    #[serde(default)]
    pub current_route: Option<RouteNodeKind>,
    #[serde(default)]
    pub route_history: Vec<RouteResolution>,
    pub core_offer: Option<[CoreKind; 3]>,
    next_unit_id: u64,
    rng_state: u64,
    #[serde(flatten, default)]
    legacy_fields: BTreeMap<String, Value>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GameError {
    #[error("the run has ended")]
    RunEnded,
    #[error("this action is not available during this phase")]
    WrongPhase,
    #[error("no spins remain")]
    NoSpins,
    #[error("not enough gold")]
    NotEnoughGold,
    #[error("unit capacity reached; absorb a unit before spinning again")]
    UnitCapacityReached,
    #[error("invalid column or direction")]
    InvalidNudge,
    #[error("nudging has already been used this wave")]
    NudgeSpent,
    #[error("unit does not exist")]
    UnitNotFound,
    #[error("a unit cannot absorb itself")]
    SameUnit,
    #[error("the target unit is locked")]
    TargetLocked,
    #[error("the donor unit is locked")]
    DonorLocked,
    #[error("promotion choice is not valid for this unit")]
    InvalidPromotion,
    #[error("choose the pending promotion before absorbing again or advancing")]
    PromotionChoiceRequired,
    #[error("core offer is not available or the selected index is invalid")]
    InvalidCoreChoice,
    #[error("choose an offered Core before starting the next wave")]
    CoreChoiceRequired,
    #[error("resolve the journey event before starting the next wave")]
    JourneyEventRequired,
    #[error("there is no pending journey event")]
    NoJourneyEvent,
    #[error("journey event choice is invalid")]
    InvalidJourneyChoice,
    #[error("choose a route before starting the next wave")]
    JourneyRouteRequired,
    #[error("there is no pending route choice")]
    NoJourneyRoute,
    #[error("route choice is invalid for this expedition stage")]
    InvalidRouteChoice,
    #[error("item is not available or the selected item is invalid")]
    InvalidItem,
}

impl GameState {
    pub fn new(seed: u64, run_id: impl Into<String>) -> Self {
        let mut state = Self {
            run_id: run_id.into(),
            seed,
            wave: 1,
            phase: RunPhase::Preparation,
            gold: 500,
            hearts: 5,
            unit_limit: 5,
            spins_remaining: 6,
            spins_used: 0,
            next_spin_cost: 100,
            shop_prices: item_prices(),
            ruleset_version: 4,
            nudge_available: true,
            board: [[UnitClass::Guardian; 3]; 3],
            units: Vec::new(),
            cores: Vec::new(),
            items: Vec::new(),
            last_spin: None,
            last_battle: None,
            pending_event: None,
            event_history: Vec::new(),
            pending_route: None,
            current_route: None,
            route_history: Vec::new(),
            core_offer: None,
            next_unit_id: 1,
            rng_state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
            legacy_fields: BTreeMap::new(),
        };
        let starter = state.spawn_unit(UnitClass::Guardian);
        state.units.push(starter);
        state
    }

    pub fn spin_cost(&self) -> u32 {
        100 + u32::from(self.spins_used) * 50
    }

    pub fn migrate_legacy_state(&mut self) -> bool {
        if self.ruleset_version >= 4 {
            return false;
        }

        if self.ruleset_version < 2 {
            if self.phase == RunPhase::Intermission
                && self.last_battle.is_some()
                && self.pending_event.is_none()
                && self.pending_route.is_none()
                && self.current_route.is_none()
            {
                let current_event_id = format!("wave-{}-event", self.wave);
                let current_event_was_resolved = self
                    .event_history
                    .iter()
                    .any(|resolution| resolution.event_id == current_event_id);

                if current_event_was_resolved {
                    self.pending_route =
                        Some(self.generate_route_options(self.wave.saturating_add(1)));
                } else {
                    self.pending_event = Some(self.generate_journey_event());
                }
            }
            self.ruleset_version = 2;
        }

        if self.ruleset_version < 3 {
            for unit in &mut self.units {
                if unit.traits.is_empty() {
                    let mixed = self.seed
                        ^ unit.id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ 0xD1B5_4A32_D192_ED03;
                    let rolled_trait = UnitTrait::from_roll((mixed ^ (mixed >> 29)) as u32);
                    if rolled_trait == UnitTrait::Stout {
                        unit.health = unit.health.saturating_add(3);
                        if let Some(current) = unit.current_health.as_mut() {
                            *current = current.saturating_add(3).min(unit.health);
                        }
                    }
                    unit.traits.push(rolled_trait);
                }
                if unit.imprints.is_empty() {
                    if let Some(legacy) = unit.imprint.as_deref() {
                        if let Some(kind) = UnitImprint::from_legacy_name(legacy) {
                            unit.imprints.push(UnitImprintSlot { kind, rank: 1 });
                        }
                    }
                }
            }
            self.ruleset_version = 3;
        }

        if self.ruleset_version < 4 {
            for unit in &mut self.units {
                if unit.promotion_path.is_empty() {
                    if let Some(legacy) = unit.promotion.as_deref() {
                        if let Some(node) = PromotionNode::from_label(legacy) {
                            unit.promotion_path.push(node);
                        }
                    }
                }
                if unit.pending_promotion {
                    if let Some(options) = promotion_options_for(unit) {
                        unit.promotion_options = [
                            options[0].label().to_string(),
                            options[1].label().to_string(),
                        ];
                    }
                }
            }
            self.ruleset_version = 4;
        }
        true
    }
    pub fn spin(&mut self) -> Result<SpinReport, GameError> {
        self.ensure_preparation()?;
        if self.units.len() > self.unit_limit {
            return Err(GameError::UnitCapacityReached);
        }
        if self.spins_remaining == 0 {
            return Err(GameError::NoSpins);
        }
        let cost = self.spin_cost();
        if self.gold < cost {
            return Err(GameError::NotEnoughGold);
        }
        self.gold -= cost;
        self.spins_remaining -= 1;
        self.spins_used = self.spins_used.saturating_add(1);
        self.next_spin_cost = self.spin_cost();
        let mut board = [[UnitClass::Guardian; 3]; 3];
        for row in &mut board {
            for cell in row {
                *cell = self.random_class();
            }
        }
        self.board = board;
        let wins = self.resolve_lines();
        let jackpot = is_jackpot(&board);
        let gold_awarded = if jackpot {
            160
        } else {
            (wins.len() as u32) * 12
        };
        self.gold = self.gold.saturating_add(gold_awarded);
        let report = SpinReport {
            cost,
            board,
            wins,
            jackpot,
            gold_awarded,
        };
        self.last_spin = Some(report.clone());
        Ok(report)
    }

    pub fn nudge(&mut self, column: usize, direction: i8) -> Result<SpinReport, GameError> {
        self.ensure_preparation()?;
        if !self.nudge_available {
            return Err(GameError::NudgeSpent);
        }
        if column >= BOARD_SIZE || ![-1, 1].contains(&direction) {
            return Err(GameError::InvalidNudge);
        }
        let before = self.last_spin.clone().ok_or(GameError::InvalidNudge)?;
        let old_wins: Vec<(usize, UnitClass)> =
            before.wins.iter().map(|w| (w.line, w.class)).collect();
        let shift = if direction < 0 { 1 } else { 2 };
        let old = [
            self.board[0][column],
            self.board[1][column],
            self.board[2][column],
        ];
        for row in 0..BOARD_SIZE {
            self.board[row][column] = old[(row + shift) % BOARD_SIZE];
        }
        let all_wins = self.matching_lines();
        let mut new_wins = Vec::new();
        for (line, class) in all_wins {
            if !old_wins.contains(&(line, class)) {
                let unit = self.spawn_unit(class);
                new_wins.push(LineWin {
                    line,
                    class,
                    unit_id: unit.id,
                });
                self.units.push(unit);
            }
        }
        self.nudge_available = false;
        let mut report = before;
        report.board = self.board;
        report.wins.extend(new_wins);
        self.last_spin = Some(report.clone());
        Ok(report)
    }

    pub fn absorb(&mut self, target_id: u64, donor_id: u64) -> Result<(), GameError> {
        self.ensure_management_phase()?;
        if target_id == donor_id {
            return Err(GameError::SameUnit);
        }
        let target_index = self
            .units
            .iter()
            .position(|u| u.id == target_id)
            .ok_or(GameError::UnitNotFound)?;
        let donor_index = self
            .units
            .iter()
            .position(|u| u.id == donor_id)
            .ok_or(GameError::UnitNotFound)?;
        if self.units[target_index].locked {
            return Err(GameError::TargetLocked);
        }
        if self.units[donor_index].locked {
            return Err(GameError::DonorLocked);
        }
        if self.units[target_index].pending_promotion || self.units[donor_index].pending_promotion {
            return Err(GameError::PromotionChoiceRequired);
        }
        let donor = self.units.remove(donor_index);
        let target_index = self
            .units
            .iter()
            .position(|u| u.id == target_id)
            .ok_or(GameError::UnitNotFound)?;
        let target = &mut self.units[target_index];
        target.absorb_level = target.absorb_level.saturating_add(1);
        target.level = target.level.saturating_add(1);
        target.attack = target.attack.saturating_add((donor.attack / 5).max(1));
        let health_bonus = (donor.health / 6).max(1);
        target.health = target.health.saturating_add(health_bonus);
        if let Some(current) = target.current_health.as_mut() {
            *current = current.saturating_add(health_bonus).min(target.health);
        }
        if target.imprint.is_none() {
            target.imprint = Some(donor.class.imprint().to_string());
        }
        let inherited_imprint = UnitImprint::from_class(donor.class);
        if let Some(slot) = target
            .imprints
            .iter_mut()
            .find(|slot| slot.kind == inherited_imprint)
        {
            slot.rank = slot.rank.saturating_add(1).min(3);
        } else if target.imprints.len() < imprint_slot_capacity(target.absorb_level) {
            target.imprints.push(UnitImprintSlot {
                kind: inherited_imprint,
                rank: 1,
            });
        }
        for inherited_trait in donor.traits {
            if target.traits.len() < 3 && !target.traits.contains(&inherited_trait) {
                if inherited_trait == UnitTrait::Stout {
                    target.health = target.health.saturating_add(3);
                    if let Some(current) = target.current_health.as_mut() {
                        *current = current.saturating_add(3).min(target.health);
                    }
                }
                target.traits.push(inherited_trait);
            }
        }
        if target.absorb_level == 5 || target.absorb_level == 12 {
            target.pending_promotion = true;
            if let Some(options) = promotion_options_for(target) {
                target.promotion_options = [
                    options[0].label().to_string(),
                    options[1].label().to_string(),
                ];
            }
        }
        Ok(())
    }

    pub fn choose_promotion(&mut self, unit_id: u64, choice: &str) -> Result<(), GameError> {
        self.ensure_management_phase()?;
        let unit = self
            .units
            .iter_mut()
            .find(|u| u.id == unit_id)
            .ok_or(GameError::UnitNotFound)?;
        let eligible = promotion_options_for(unit).ok_or(GameError::InvalidPromotion)?;
        let selected = PromotionNode::from_label(choice).ok_or(GameError::InvalidPromotion)?;
        if !unit.pending_promotion || !eligible.contains(&selected) {
            return Err(GameError::InvalidPromotion);
        }

        unit.promotion_path.push(selected);
        unit.promotion = Some(selected.label().to_string());
        unit.pending_promotion = false;
        apply_promotion_effect(unit, selected);
        if unit.absorb_level >= 12 && unit.promotion_path.len() == 1 {
            if let Some(next_options) = promotion_options_for(unit) {
                unit.pending_promotion = true;
                unit.promotion_options = [
                    next_options[0].label().to_string(),
                    next_options[1].label().to_string(),
                ];
            }
        }
        Ok(())
    }

    pub fn toggle_lock(&mut self, unit_id: u64) -> Result<(), GameError> {
        self.ensure_management_phase()?;
        let unit = self
            .units
            .iter_mut()
            .find(|u| u.id == unit_id)
            .ok_or(GameError::UnitNotFound)?;
        unit.locked = !unit.locked;
        Ok(())
    }

    pub fn battle(&mut self) -> Result<BattleReport, GameError> {
        self.ensure_preparation()?;
        let boss = self.wave % 5 == 0;
        let route = self.current_route;
        let elite = route == Some(RouteNodeKind::Elite) && !boss;
        let boss_gate = boss && route == Some(RouteNodeKind::BossGate);
        let army_base = self.units.iter().fold(0u32, |total, unit| {
            let unit_power = unit
                .attack
                .saturating_add(unit.health / 4)
                .saturating_add(u32::from(unit.level).saturating_mul(2));
            total.saturating_add(unit_power)
        });
        let item_bonus = self
            .items
            .iter()
            .filter(|item| **item == ItemKind::SharpeningStone)
            .count() as u32
            * 3;
        let core_percent = 100
            + self
                .cores
                .iter()
                .filter(|core| **core == CoreKind::Might)
                .count() as u32
                * 12;
        let class_synergy = self
            .units
            .iter()
            .fold([0u8; 6], |mut counts, unit| {
                let index = match unit.class {
                    UnitClass::Guardian => 0,
                    UnitClass::Archer => 1,
                    UnitClass::Mage => 2,
                    UnitClass::Cleric => 3,
                    UnitClass::Rogue => 4,
                    UnitClass::Beast => 5,
                };
                counts[index] = counts[index].saturating_add(1);
                counts
            })
            .iter()
            .any(|count| *count >= 3);
        let synergy_percent = if class_synergy { 110 } else { 100 };
        let army_power = apply_boss_gate_bonus(
            army_base
                .saturating_add(item_bonus)
                .saturating_mul(core_percent)
                .saturating_mul(synergy_percent)
                / 10_000,
            boss_gate,
        );

        let mut allies: Vec<Combatant> = self
            .units
            .iter()
            .map(|unit| Combatant {
                id: unit.id,
                name: format!("{} #{}", unit.class.label(), unit.id),
                class: Some(unit.class),
                position: FormationPosition::default(),
                traits: unit.traits.clone(),
                imprints: unit.imprints.clone(),
                attack: unit.attack,
                max_health: unit.health.max(1),
                current_health: unit
                    .current_health
                    .unwrap_or(unit.health)
                    .min(unit.health)
                    .max(1),
                initiative: class_initiative(unit.class)
                    .saturating_add(trait_initiative_bonus(&unit.traits)),
                boss: false,
            })
            .collect();
        let mut enemies = build_enemy_party(self.wave, boss, elite);
        assign_formation_positions(&mut allies, true);
        assign_formation_positions(&mut enemies, false);
        let ally_snapshots = allies
            .iter()
            .map(|unit| CombatantSnapshot {
                id: unit.id,
                name: unit.name.clone(),
                class: unit.class,
                max_health: unit.max_health,
                current_health: unit.current_health,
                boss: unit.boss,
                position: Some(unit.position),
            })
            .collect::<Vec<_>>();
        let enemy_snapshots = enemies
            .iter()
            .map(|unit| CombatantSnapshot {
                id: unit.id,
                name: unit.name.clone(),
                class: unit.class,
                max_health: unit.max_health,
                current_health: unit.current_health,
                boss: unit.boss,
                position: Some(unit.position),
            })
            .collect::<Vec<_>>();
        let enemy_power = enemies.iter().fold(0u32, |total, enemy| {
            total
                .saturating_add(enemy.attack)
                .saturating_add(enemy.max_health / 4)
        });
        let mut events = Vec::new();
        let mut rounds = 0u32;

        for tick in 1..=40 {
            if allies.is_empty() || enemies.is_empty() {
                break;
            }
            rounds = tick;
            allies.sort_by_key(|unit| (std::cmp::Reverse(unit.initiative), unit.id));

            for actor_index in 0..allies.len() {
                if allies[actor_index].current_health == 0 || enemies.is_empty() {
                    continue;
                }
                let actor = allies[actor_index].clone();
                let target_index = select_target_index(&enemies, &actor, false)
                    .expect("enemy list is checked as non-empty");
                let target = enemies[target_index].clone();
                let class_bonus = match actor.class {
                    Some(UnitClass::Rogue) => 2,
                    Some(UnitClass::Archer) if tick % 2 == 0 => 2,
                    Some(UnitClass::Beast)
                        if target.current_health.saturating_mul(2) > target.max_health =>
                    {
                        1
                    }
                    _ => 0,
                };
                let imprint_bonus = imprint_attack_bonus(&actor, &target, tick);
                let attack = actor
                    .attack
                    .saturating_add(class_bonus)
                    .saturating_add(imprint_bonus)
                    .saturating_add(item_bonus / 3);
                let base_damage = attack
                    .saturating_mul(core_percent)
                    .saturating_mul(synergy_percent)
                    / 10_000u32;
                let damage = apply_boss_gate_bonus(base_damage, boss_gate);
                let target_health = &mut enemies[target_index].current_health;
                *target_health = target_health.saturating_sub(damage);
                let remaining = *target_health;
                events.push(BattleEvent {
                    tick,
                    kind: BattleEventKind::AllyAttack,
                    actor_id: actor.id,
                    target_id: target.id,
                    actor: actor.name.clone(),
                    target: target.name.clone(),
                    amount: damage,
                    remaining_health: remaining,
                    legacy_fields: BTreeMap::new(),
                });
                if remaining == 0 {
                    events.push(BattleEvent {
                        tick,
                        kind: BattleEventKind::EnemyDefeated,
                        actor_id: actor.id,
                        target_id: target.id,
                        actor: actor.name.clone(),
                        target: target.name.clone(),
                        amount: 0,
                        remaining_health: 0,
                        legacy_fields: BTreeMap::new(),
                    });
                    enemies.remove(target_index);
                }

                let class_splash: u32 = if actor.class == Some(UnitClass::Mage) {
                    2
                } else {
                    0
                };
                let imprint_splash =
                    imprint_rank_bonus(&actor.imprints, UnitImprint::Spellpower, 2);
                if class_splash.saturating_add(imprint_splash) > 0
                    && tick % 2 == 0
                    && !enemies.is_empty()
                {
                    let splash_index = select_target_index(&enemies, &actor, false)
                        .expect("enemy list is checked as non-empty");
                    let splash_target = enemies[splash_index].clone();
                    let splash_base_damage = class_splash
                        .saturating_add(imprint_splash)
                        .saturating_mul(core_percent)
                        / 100;
                    let splash_damage = apply_boss_gate_bonus(splash_base_damage, boss_gate).max(1);
                    enemies[splash_index].current_health = enemies[splash_index]
                        .current_health
                        .saturating_sub(splash_damage);
                    let splash_remaining = enemies[splash_index].current_health;
                    events.push(BattleEvent {
                        tick,
                        kind: BattleEventKind::AllyAttack,
                        actor_id: actor.id,
                        target_id: splash_target.id,
                        actor: format!("{} (spell)", actor.name),
                        target: splash_target.name.clone(),
                        amount: splash_damage.max(1),
                        remaining_health: splash_remaining,
                        legacy_fields: BTreeMap::new(),
                    });
                    if splash_remaining == 0 {
                        events.push(BattleEvent {
                            tick,
                            kind: BattleEventKind::EnemyDefeated,
                            actor_id: actor.id,
                            target_id: splash_target.id,
                            actor: actor.name.clone(),
                            target: splash_target.name,
                            amount: 0,
                            remaining_health: 0,
                            legacy_fields: BTreeMap::new(),
                        });
                        enemies.remove(splash_index);
                    }
                }

                let class_healing: u32 = if actor.class == Some(UnitClass::Cleric) {
                    2
                } else {
                    0
                };
                let imprint_healing = imprint_rank_bonus(&actor.imprints, UnitImprint::Mending, 1);
                if class_healing.saturating_add(imprint_healing) > 0 && tick % 2 == 0 {
                    if let Some((ally_index, _)) = allies
                        .iter()
                        .enumerate()
                        .filter(|(_, ally)| {
                            ally.current_health > 0 && ally.current_health < ally.max_health
                        })
                        .min_by_key(|(_, ally)| {
                            (
                                ally.current_health.saturating_mul(100) / ally.max_health.max(1),
                                ally.id,
                            )
                        })
                    {
                        let healing = class_healing.saturating_add(imprint_healing);
                        let healed = healing
                            .min(allies[ally_index].max_health - allies[ally_index].current_health);
                        allies[ally_index].current_health =
                            allies[ally_index].current_health.saturating_add(healed);
                        events.push(BattleEvent {
                            tick,
                            kind: BattleEventKind::UnitHealed,
                            actor_id: actor.id,
                            target_id: allies[ally_index].id,
                            actor: actor.name.clone(),
                            target: allies[ally_index].name.clone(),
                            amount: healed,
                            remaining_health: allies[ally_index].current_health,
                            legacy_fields: BTreeMap::new(),
                        });
                    }
                }
            }

            let enemy_turn: Vec<Combatant> = enemies.clone();
            for enemy in enemy_turn {
                if !enemies
                    .iter()
                    .any(|current| current.id == enemy.id && current.current_health > 0)
                {
                    continue;
                }
                let target_index = select_target_index(&allies, &enemy, true);
                let Some(target_index) = target_index else {
                    break;
                };
                let target = allies[target_index].clone();
                if enemy.boss && tick % 3 == 0 {
                    events.push(BattleEvent {
                        tick,
                        kind: BattleEventKind::BossTelegraph,
                        actor_id: enemy.id,
                        target_id: target.id,
                        actor: enemy.name.clone(),
                        target: format!("{} · lane {}", target.name, target.position.lane + 1),
                        amount: 0,
                        remaining_health: target.current_health,
                        legacy_fields: BTreeMap::new(),
                    });
                }
                let telegraph_bonus = if enemy.boss && tick % 3 == 0 { 2 } else { 0 };
                let guard_reduction = u32::from(target.class == Some(UnitClass::Guardian))
                    .saturating_add(trait_damage_reduction(&target.traits))
                    .saturating_add(imprint_rank_bonus(
                        &target.imprints,
                        UnitImprint::Fortify,
                        1,
                    ));
                let damage = enemy
                    .attack
                    .saturating_add(telegraph_bonus)
                    .saturating_sub(guard_reduction)
                    .max(1);
                allies[target_index].current_health =
                    allies[target_index].current_health.saturating_sub(damage);
                let remaining = allies[target_index].current_health;
                events.push(BattleEvent {
                    tick,
                    kind: BattleEventKind::EnemyAttack,
                    actor_id: enemy.id,
                    target_id: target.id,
                    actor: enemy.name.clone(),
                    target: target.name.clone(),
                    amount: damage,
                    remaining_health: remaining,
                    legacy_fields: BTreeMap::new(),
                });
                if remaining == 0 {
                    events.push(BattleEvent {
                        tick,
                        kind: BattleEventKind::AllyDefeated,
                        actor_id: enemy.id,
                        target_id: target.id,
                        actor: enemy.name.clone(),
                        target: target.name,
                        amount: 0,
                        remaining_health: 0,
                        legacy_fields: BTreeMap::new(),
                    });
                }
            }

            allies.retain(|ally| ally.current_health > 0);
            if allies.is_empty() || enemies.is_empty() {
                break;
            }
        }

        let victory = enemies.is_empty();
        for unit in &mut self.units {
            if let Some(survivor) = allies.iter().find(|ally| ally.id == unit.id) {
                unit.current_health = if survivor.current_health >= unit.health {
                    None
                } else {
                    Some(survivor.current_health)
                };
            } else {
                unit.current_health = Some(0);
            }
        }
        let surviving_ids: Vec<u64> = allies.iter().map(|ally| ally.id).collect();
        self.units.retain(|unit| surviving_ids.contains(&unit.id));

        let raw_damage = if victory {
            0
        } else {
            1 + ((enemies.len() as u32).saturating_sub(1) / 2).min(2)
        };
        let has_vitality = self.items.contains(&ItemKind::VitalityCharm);
        let damage_taken = if has_vitality && raw_damage > 0 {
            raw_damage.saturating_sub(1)
        } else {
            raw_damage
        };
        self.hearts = self
            .hearts
            .saturating_sub(damage_taken.min(u32::from(u8::MAX)) as u8);

        let mut gold_awarded = if victory {
            35u32
                .saturating_add(self.wave.saturating_mul(9))
                .saturating_add(if boss { 50 } else { 0 })
                .saturating_add(if elite { 35 } else { 0 })
        } else {
            10
        };
        let fortune = self
            .cores
            .iter()
            .filter(|core| **core == CoreKind::Fortune)
            .count() as u32;
        gold_awarded = gold_awarded.saturating_mul(100 + fortune * 15) / 100;
        self.gold = self.gold.saturating_add(gold_awarded);
        if boss && victory && self.cores.len() < 8 {
            self.core_offer = Some([CoreKind::Fortune, CoreKind::Might, CoreKind::Command]);
        }
        if self.hearts == 0 {
            self.phase = RunPhase::Lost;
            self.pending_event = None;
        } else {
            self.phase = RunPhase::Intermission;
            let event = self.generate_journey_event();
            self.pending_event = Some(event);
        }
        events.push(BattleEvent {
            tick: rounds,
            kind: BattleEventKind::BattleEnded,
            actor_id: 0,
            target_id: 0,
            actor: "Squad".to_string(),
            target: if victory { "Victory" } else { "Defeat" }.to_string(),
            amount: damage_taken,
            remaining_health: u32::from(self.hearts),
            legacy_fields: BTreeMap::new(),
        });
        let report = BattleReport {
            wave: self.wave,
            boss,
            army_power,
            enemy_power,
            victory,
            damage_taken,
            gold_awarded,
            rounds,
            events,
            route,
            allies: ally_snapshots,
            enemies: enemy_snapshots,
            legacy_fields: BTreeMap::new(),
        };
        self.last_battle = Some(report.clone());
        self.current_route = None;
        Ok(report)
    }

    fn generate_journey_event(&mut self) -> JourneyEvent {
        let roll = self.random_u32() % 100;
        let kind = match roll {
            0..=24 => JourneyEventKind::LostCache,
            25..=44 => JourneyEventKind::MoonwellShrine,
            45..=64 => JourneyEventKind::TravellingMerchant,
            65..=79 => JourneyEventKind::WoundedRanger,
            _ => JourneyEventKind::BanditAmbush,
        };
        let (title, description, choices) = match kind {
            JourneyEventKind::LostCache => (
                "A cache beneath the roots",
                "A moss-covered chest lies half-buried beside the old road. Something valuable remains inside.",
                vec![
                    ("Take the gold", "Gain 70 gold."),
                    ("Drink the tonic", "Restore one heart, up to the run limit."),
                ],
            ),
            JourneyEventKind::MoonwellShrine => (
                "The moonwell shrine",
                "Silver water circles a cracked stone altar. The shrine answers only one offering.",
                vec![
                    (
                        "Offer 60 gold",
                        "Restore up to 4 health to every surviving unit.",
                    ),
                    ("Take the blessing", "Every surviving unit gains 2 attack."),
                ],
            ),
            JourneyEventKind::TravellingMerchant => (
                "A travelling merchant",
                "A lantern-lit cart blocks the narrow forest path. Its owner has one rare supply.",
                vec![
                    (
                        "Buy a sharpening stone · 80 gold",
                        "Gain a permanent battle attack item.",
                    ),
                    ("Trade stories", "Leave peacefully and gain 25 gold."),
                ],
            ),
            JourneyEventKind::WoundedRanger => (
                "A wounded ranger",
                "A scout from the northern trail offers to join, if you can spare supplies.",
                vec![
                    (
                        "Recruit · 50 gold",
                        "Recruit a random class if your formation has room.",
                    ),
                    (
                        "Share provisions",
                        "Gain 35 gold from the ranger's recovered map.",
                    ),
                ],
            ),
            JourneyEventKind::BanditAmbush => (
                "Bandits on the old road",
                "Masked bandits demand payment. You can surrender your purse or fight through.",
                vec![
                    ("Pay the toll", "Lose 40 gold and avoid injury."),
                    ("Stand your ground", "Gain 90 gold, but lose one heart."),
                ],
            ),
        };
        JourneyEvent {
            id: format!("wave-{}-event", self.wave),
            wave: self.wave,
            kind,
            title: title.to_string(),
            description: description.to_string(),
            choices: choices
                .into_iter()
                .map(|(label, description)| JourneyChoice {
                    label: label.to_string(),
                    description: description.to_string(),
                })
                .collect(),
        }
    }

    pub fn resolve_journey_event(&mut self, choice_index: usize) -> Result<(), GameError> {
        if self.phase != RunPhase::Intermission {
            return Err(GameError::WrongPhase);
        }
        let event = self
            .pending_event
            .clone()
            .ok_or(GameError::NoJourneyEvent)?;
        if choice_index >= event.choices.len() {
            return Err(GameError::InvalidJourneyChoice);
        }
        let outcome = match event.kind {
            JourneyEventKind::LostCache => {
                if choice_index == 0 {
                    self.gold = self.gold.saturating_add(70);
                    "Recovered 70 gold.".to_string()
                } else {
                    self.hearts = self.hearts.saturating_add(1).min(5);
                    "The tonic restored one heart.".to_string()
                }
            }
            JourneyEventKind::MoonwellShrine => {
                if choice_index == 0 {
                    if self.gold < 60 {
                        return Err(GameError::NotEnoughGold);
                    }
                    self.gold -= 60;
                    for unit in &mut self.units {
                        unit.current_health = Some(
                            unit.current_health
                                .unwrap_or(unit.health)
                                .saturating_add(4)
                                .min(unit.health),
                        );
                        if unit.current_health == Some(unit.health) {
                            unit.current_health = None;
                        }
                    }
                    "The moonwell restored up to 4 health to every survivor.".to_string()
                } else {
                    for unit in &mut self.units {
                        unit.attack = unit.attack.saturating_add(2);
                    }
                    "The moonwell blessed the army: +2 attack to every survivor.".to_string()
                }
            }
            JourneyEventKind::TravellingMerchant => {
                if choice_index == 0 {
                    if self.gold < 80 {
                        return Err(GameError::NotEnoughGold);
                    }
                    self.gold -= 80;
                    self.items.push(ItemKind::SharpeningStone);
                    "Purchased a sharpening stone.".to_string()
                } else {
                    self.gold = self.gold.saturating_add(25);
                    "The merchant shared a useful map: +25 gold.".to_string()
                }
            }
            JourneyEventKind::WoundedRanger => {
                if choice_index == 0 {
                    if self.gold < 50 {
                        return Err(GameError::NotEnoughGold);
                    }
                    if self.units.len() >= self.unit_limit {
                        return Err(GameError::UnitCapacityReached);
                    }
                    self.gold -= 50;
                    let class = self.random_class();
                    let recruit = self.spawn_unit(class);
                    self.units.push(recruit);
                    format!("A {:?} ranger joined the formation.", class)
                } else {
                    self.gold = self.gold.saturating_add(35);
                    "The ranger shared a recovered map: +35 gold.".to_string()
                }
            }
            JourneyEventKind::BanditAmbush => {
                if choice_index == 0 {
                    if self.gold < 40 {
                        return Err(GameError::NotEnoughGold);
                    }
                    self.gold -= 40;
                    "Paid the toll. The army escaped without injury.".to_string()
                } else {
                    self.gold = self.gold.saturating_add(90);
                    self.hearts = self.hearts.saturating_sub(1);
                    if self.hearts == 0 {
                        self.phase = RunPhase::Lost;
                    }
                    "The bandits fled. Recovered 90 gold, but lost one heart.".to_string()
                }
            }
        };

        self.event_history.push(JourneyEventResolution {
            event_id: event.id,
            choice_index,
            outcome,
        });
        self.pending_event = None;
        if self.phase == RunPhase::Intermission {
            self.pending_route = Some(self.generate_route_options(self.wave.saturating_add(1)));
        } else {
            self.pending_route = None;
        }
        Ok(())
    }

    fn generate_route_options(&mut self, target_wave: u32) -> Vec<RouteOption> {
        let kinds = if target_wave % 5 == 0 {
            [
                RouteNodeKind::Rest,
                RouteNodeKind::Merchant,
                RouteNodeKind::BossGate,
                RouteNodeKind::BossGate,
            ]
        } else {
            [
                RouteNodeKind::Battle,
                RouteNodeKind::Rest,
                RouteNodeKind::Merchant,
                RouteNodeKind::Elite,
            ]
        };
        let start = (self.random_u32() % 4) as usize;
        let mut selected = Vec::with_capacity(3);
        for offset in 0..4 {
            let kind = kinds[(start + offset) % 4];
            if selected
                .iter()
                .any(|option: &RouteOption| option.kind == kind)
            {
                continue;
            }
            let (title, description) = match kind {
                RouteNodeKind::Battle => (
                    "Old forest road",
                    "A standard encounter. No detours, no extra danger.",
                ),
                RouteNodeKind::Rest => (
                    "Mosslight sanctuary",
                    "Recover one heart and restore 5 health to each surviving companion.",
                ),
                RouteNodeKind::Merchant => (
                    "Caravan crossing",
                    "Find a travelling supply cart and gain 75 gold for the expedition.",
                ),
                RouteNodeKind::Elite => (
                    "Thornwarden lair",
                    "Face an elite enemy group. The route pays an extra 35 gold if you win.",
                ),
                RouteNodeKind::BossGate => (
                    "Ancient boss gate",
                    "The next boss waits beyond these gates. Allied attacks gain 15% damage in the boss battle.",
                ),
            };
            selected.push(RouteOption {
                id: format!(
                    "route-{target_wave}-{}",
                    match kind {
                        RouteNodeKind::Battle => "battle",
                        RouteNodeKind::Rest => "rest",
                        RouteNodeKind::Merchant => "merchant",
                        RouteNodeKind::Elite => "elite",
                        RouteNodeKind::BossGate => "boss",
                    }
                ),
                kind,
                title: title.to_string(),
                description: description.to_string(),
            });
            if selected.len() == 3 {
                break;
            }
        }
        selected
    }

    pub fn choose_route(&mut self, index: usize) -> Result<(), GameError> {
        if self.phase != RunPhase::Intermission {
            return Err(GameError::WrongPhase);
        }
        if self.pending_event.is_some() {
            return Err(GameError::JourneyEventRequired);
        }
        let options = self
            .pending_route
            .clone()
            .ok_or(GameError::NoJourneyRoute)?;
        let option = options
            .get(index)
            .cloned()
            .ok_or(GameError::InvalidRouteChoice)?;
        let target_wave = self.wave.saturating_add(1);
        if option.kind == RouteNodeKind::BossGate && target_wave % 5 != 0 {
            return Err(GameError::InvalidRouteChoice);
        }
        let outcome = match option.kind {
            RouteNodeKind::Battle => "Entered the standard forest route.".to_string(),
            RouteNodeKind::Rest => {
                self.hearts = self.hearts.saturating_add(1).min(5);
                for unit in &mut self.units {
                    let health = unit.current_health.unwrap_or(unit.health);
                    let restored = health.saturating_add(5).min(unit.health);
                    unit.current_health = (restored < unit.health).then_some(restored);
                }
                "Rested at Mosslight sanctuary: +1 heart and up to 5 health per survivor."
                    .to_string()
            }
            RouteNodeKind::Merchant => {
                self.gold = self.gold.saturating_add(75);
                "Traded at the caravan crossing: +75 gold.".to_string()
            }
            RouteNodeKind::Elite => {
                "Entered Thornwarden lair: elite enemies ahead, +35 gold on victory.".to_string()
            }
            RouteNodeKind::BossGate => {
                "Entered the ancient boss gate: allied attacks gain 15% damage in this boss battle."
                    .to_string()
            }
        };
        self.route_history.push(RouteResolution {
            wave: target_wave,
            kind: option.kind,
            outcome,
        });
        self.current_route = Some(option.kind);
        self.pending_route = None;
        Ok(())
    }

    pub fn choose_core(&mut self, index: usize) -> Result<(), GameError> {
        if self.phase != RunPhase::Intermission {
            return Err(GameError::WrongPhase);
        }
        if self.cores.len() >= 8 {
            return Err(GameError::InvalidCoreChoice);
        }
        let offers = self.core_offer.ok_or(GameError::InvalidCoreChoice)?;
        let chosen = *offers.get(index).ok_or(GameError::InvalidCoreChoice)?;
        self.core_offer = None;
        self.cores.push(chosen);
        if chosen == CoreKind::Command {
            self.unit_limit = self.unit_limit.saturating_add(1);
        }
        Ok(())
    }

    pub fn buy_item(&mut self, item: ItemKind) -> Result<(), GameError> {
        if self.phase != RunPhase::Intermission {
            return Err(GameError::WrongPhase);
        }
        let cost = item.cost();
        if self.gold < cost {
            return Err(GameError::NotEnoughGold);
        }
        if item == ItemKind::HealingPotion && self.hearts >= 5 {
            return Err(GameError::InvalidItem);
        }
        self.gold -= cost;
        match item {
            ItemKind::HealingPotion => {
                self.hearts = (self.hearts + 1).min(5);
            }
            other => self.items.push(other),
        }
        Ok(())
    }

    pub fn next_wave(&mut self) -> Result<(), GameError> {
        if self.phase != RunPhase::Intermission {
            return Err(GameError::WrongPhase);
        }
        if self.units.iter().any(|unit| unit.pending_promotion) {
            return Err(GameError::PromotionChoiceRequired);
        }
        if self.core_offer.is_some() {
            return Err(GameError::CoreChoiceRequired);
        }
        if self.pending_event.is_some() {
            return Err(GameError::JourneyEventRequired);
        }
        if self.pending_route.is_some() || self.current_route.is_none() {
            return Err(GameError::JourneyRouteRequired);
        }
        self.wave = self.wave.saturating_add(1);
        self.spins_remaining = 6;
        self.spins_used = 0;
        self.next_spin_cost = 100;
        self.nudge_available = true;
        self.last_spin = None;
        self.last_battle = None;
        self.pending_event = None;
        for unit in &mut self.units {
            let restored = unit
                .current_health
                .map(|current| current.saturating_add(2).min(unit.health));
            unit.current_health = restored.filter(|current| *current < unit.health);
        }
        self.phase = RunPhase::Preparation;
        Ok(())
    }

    fn ensure_preparation(&self) -> Result<(), GameError> {
        if self.phase == RunPhase::Lost {
            Err(GameError::RunEnded)
        } else if self.phase != RunPhase::Preparation {
            Err(GameError::WrongPhase)
        } else {
            Ok(())
        }
    }

    fn ensure_management_phase(&self) -> Result<(), GameError> {
        if self.phase == RunPhase::Lost {
            return Err(GameError::RunEnded);
        }
        if matches!(self.phase, RunPhase::Preparation | RunPhase::Intermission) {
            Ok(())
        } else {
            Err(GameError::WrongPhase)
        }
    }

    fn spawn_unit(&mut self, class: UnitClass) -> Unit {
        let id = self.next_unit_id;
        self.next_unit_id = self.next_unit_id.saturating_add(1);
        let (attack, health) = class.base_stats();
        let variance = self.random_u32() % 3;
        let rolled_trait = UnitTrait::from_roll(self.random_u32());
        let options = class.promotions();
        Unit {
            id,
            class,
            level: 1,
            absorb_level: 0,
            attack: attack + variance,
            health: health
                + variance
                + if rolled_trait == UnitTrait::Stout {
                    3
                } else {
                    0
                },
            current_health: None,
            imprint: None,
            promotion: None,
            promotion_path: Vec::new(),
            pending_promotion: false,
            promotion_options: [options[0].to_string(), options[1].to_string()],
            locked: false,
            traits: vec![rolled_trait],
            imprints: Vec::new(),
            legacy_fields: BTreeMap::new(),
        }
    }

    fn matching_lines(&self) -> Vec<(usize, UnitClass)> {
        LINES
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                let first = self.board[line[0].0][line[0].1];
                let same = line.iter().all(|(r, c)| self.board[*r][*c] == first);
                same.then_some((i, first))
            })
            .collect()
    }

    fn resolve_lines(&mut self) -> Vec<LineWin> {
        let matches = self.matching_lines();
        let mut wins = Vec::with_capacity(matches.len());
        for (line, class) in matches {
            let unit = self.spawn_unit(class);
            wins.push(LineWin {
                line,
                class,
                unit_id: unit.id,
            });
            self.units.push(unit);
        }
        wins
    }

    fn random_class(&mut self) -> UnitClass {
        match self.random_u32() % 6 {
            0 => UnitClass::Guardian,
            1 => UnitClass::Archer,
            2 => UnitClass::Mage,
            3 => UnitClass::Cleric,
            4 => UnitClass::Rogue,
            _ => UnitClass::Beast,
        }
    }

    fn random_u32(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x >> 16) as u32
    }
}

fn add_unit_trait(unit: &mut Unit, kind: UnitTrait) {
    if unit.traits.len() >= 3 || unit.traits.contains(&kind) {
        return;
    }
    if kind == UnitTrait::Stout {
        unit.health = unit.health.saturating_add(3);
        if let Some(current) = unit.current_health.as_mut() {
            *current = current.saturating_add(3).min(unit.health);
        }
    }
    unit.traits.push(kind);
}

fn add_unit_imprint(unit: &mut Unit, kind: UnitImprint) {
    if let Some(existing) = unit.imprints.iter_mut().find(|slot| slot.kind == kind) {
        existing.rank = existing.rank.saturating_add(1).min(3);
    } else if unit.imprints.len() < imprint_slot_capacity(unit.absorb_level) {
        unit.imprints.push(UnitImprintSlot { kind, rank: 1 });
    }
}

fn grant_promotion_health(unit: &mut Unit, amount: u32) {
    unit.health = unit.health.saturating_add(amount);
    if let Some(current) = unit.current_health.as_mut() {
        *current = current.saturating_add(amount).min(unit.health);
    }
}

fn apply_promotion_effect(unit: &mut Unit, node: PromotionNode) {
    match node {
        PromotionNode::Warden | PromotionNode::Bulwark | PromotionNode::Templar => {
            grant_promotion_health(unit, 8);
        }
        PromotionNode::Crossbowman
        | PromotionNode::Pathfinder
        | PromotionNode::Stormcaller
        | PromotionNode::Arcanist
        | PromotionNode::Oracle
        | PromotionNode::Duelist
        | PromotionNode::Trickster
        | PromotionNode::Ravager
        | PromotionNode::DireBeast => {
            unit.attack = unit.attack.saturating_add(4);
        }
        PromotionNode::Vanguard => unit.attack = unit.attack.saturating_add(6),
        PromotionNode::Sentinel => grant_promotion_health(unit, 10),
        PromotionNode::Aegis => {
            grant_promotion_health(unit, 10);
            add_unit_trait(unit, UnitTrait::Guarded);
        }
        PromotionNode::Stonewall => {
            grant_promotion_health(unit, 12);
            add_unit_imprint(unit, UnitImprint::Fortify);
        }
        PromotionNode::Deadeye => unit.attack = unit.attack.saturating_add(6),
        PromotionNode::Ballista => {
            unit.attack = unit.attack.saturating_add(4);
            grant_promotion_health(unit, 4);
        }
        PromotionNode::Windrunner => add_unit_trait(unit, UnitTrait::Swift),
        PromotionNode::Trailblazer => {
            grant_promotion_health(unit, 5);
            add_unit_imprint(unit, UnitImprint::Pierce);
        }
        PromotionNode::Tempest => unit.attack = unit.attack.saturating_add(7),
        PromotionNode::Starcaller => {
            unit.attack = unit.attack.saturating_add(3);
            add_unit_imprint(unit, UnitImprint::Spellpower);
        }
        PromotionNode::Runesmith => add_unit_imprint(unit, UnitImprint::Spellpower),
        PromotionNode::Spellweaver => {
            unit.attack = unit.attack.saturating_add(4);
            add_unit_imprint(unit, UnitImprint::Spellpower);
        }
        PromotionNode::Paladin => {
            grant_promotion_health(unit, 8);
            add_unit_trait(unit, UnitTrait::Guarded);
        }
        PromotionNode::Lifebinder => add_unit_imprint(unit, UnitImprint::Mending),
        PromotionNode::Seer => {
            add_unit_trait(unit, UnitTrait::Swift);
            add_unit_imprint(unit, UnitImprint::Mending);
        }
        PromotionNode::Prophet => {
            grant_promotion_health(unit, 5);
            add_unit_imprint(unit, UnitImprint::Mending);
        }
        PromotionNode::Assassin => {
            unit.attack = unit.attack.saturating_add(4);
            add_unit_imprint(unit, UnitImprint::Critical);
        }
        PromotionNode::Shadowstep => {
            grant_promotion_health(unit, 4);
            add_unit_trait(unit, UnitTrait::Swift);
        }
        PromotionNode::Phantom => {
            add_unit_trait(unit, UnitTrait::Swift);
            add_unit_imprint(unit, UnitImprint::Critical);
        }
        PromotionNode::Saboteur => {
            unit.attack = unit.attack.saturating_add(4);
            add_unit_imprint(unit, UnitImprint::Pierce);
        }
        PromotionNode::Behemoth => grant_promotion_health(unit, 15),
        PromotionNode::Packlord => {
            grant_promotion_health(unit, 8);
            add_unit_trait(unit, UnitTrait::Brutal);
        }
        PromotionNode::Stalker => {
            add_unit_imprint(unit, UnitImprint::Critical);
            add_unit_imprint(unit, UnitImprint::Pierce);
        }
        PromotionNode::Alpha => {
            unit.attack = unit.attack.saturating_add(6);
            add_unit_trait(unit, UnitTrait::Brutal);
        }
    }
}

fn imprint_slot_capacity(absorb_level: u16) -> usize {
    1 + usize::from(absorb_level >= 5) + usize::from(absorb_level >= 12)
}

fn class_initiative(class: UnitClass) -> u8 {
    match class {
        UnitClass::Rogue => 10,
        UnitClass::Archer => 9,
        UnitClass::Mage => 8,
        UnitClass::Beast => 7,
        UnitClass::Guardian => 6,
        UnitClass::Cleric => 5,
    }
}

fn trait_initiative_bonus(traits: &[UnitTrait]) -> u8 {
    (traits
        .iter()
        .filter(|kind| **kind == UnitTrait::Swift)
        .count() as u8)
        .saturating_mul(2)
}

fn trait_attack_bonus(traits: &[UnitTrait]) -> u32 {
    traits
        .iter()
        .filter(|kind| **kind == UnitTrait::Brutal)
        .count() as u32
        * 2
}

fn trait_damage_reduction(traits: &[UnitTrait]) -> u32 {
    traits
        .iter()
        .filter(|kind| **kind == UnitTrait::Guarded)
        .count() as u32
}

fn imprint_rank_bonus(imprints: &[UnitImprintSlot], kind: UnitImprint, per_rank: u32) -> u32 {
    imprints
        .iter()
        .filter(|slot| slot.kind == kind)
        .fold(0u32, |total, slot| {
            total.saturating_add(u32::from(slot.rank).saturating_mul(per_rank))
        })
}

fn imprint_attack_bonus(actor: &Combatant, target: &Combatant, tick: u32) -> u32 {
    trait_attack_bonus(&actor.traits)
        .saturating_add(imprint_rank_bonus(&actor.imprints, UnitImprint::Pierce, 1))
        .saturating_add(if tick % 3 == 0 {
            imprint_rank_bonus(&actor.imprints, UnitImprint::Critical, 1)
        } else {
            0
        })
        .saturating_add(
            if target.current_health.saturating_mul(2) > target.max_health {
                imprint_rank_bonus(&actor.imprints, UnitImprint::Fury, 1)
            } else {
                0
            },
        )
}

fn apply_boss_gate_bonus(base_damage: u32, enabled: bool) -> u32 {
    if !enabled || base_damage == 0 {
        return base_damage;
    }
    let bonus = base_damage.saturating_mul(15).saturating_add(99) / 100;
    base_damage.saturating_add(bonus.max(1))
}

fn assign_formation_positions(party: &mut [Combatant], allied: bool) {
    let mut occupied = [[false; 3]; 3];
    for (index, unit) in party.iter_mut().enumerate() {
        let preferred = if allied {
            match unit.class {
                Some(UnitClass::Guardian) => FormationPosition { row: 0, lane: 1 },
                Some(UnitClass::Beast) => FormationPosition { row: 0, lane: 0 },
                Some(UnitClass::Rogue) => FormationPosition { row: 1, lane: 2 },
                Some(UnitClass::Archer) => FormationPosition { row: 2, lane: 0 },
                Some(UnitClass::Mage) => FormationPosition { row: 2, lane: 1 },
                Some(UnitClass::Cleric) => FormationPosition { row: 2, lane: 2 },
                None => FormationPosition { row: 1, lane: 1 },
            }
        } else if unit.boss {
            FormationPosition { row: 0, lane: 1 }
        } else {
            let layout = [
                FormationPosition { row: 0, lane: 1 },
                FormationPosition { row: 0, lane: 0 },
                FormationPosition { row: 2, lane: 2 },
                FormationPosition { row: 0, lane: 2 },
                FormationPosition { row: 1, lane: 0 },
                FormationPosition { row: 2, lane: 1 },
                FormationPosition { row: 1, lane: 2 },
                FormationPosition { row: 2, lane: 0 },
                FormationPosition { row: 1, lane: 1 },
            ];
            layout[index % layout.len()]
        };

        let mut selected = None;
        for row_offset in 0..3u8 {
            let row = (preferred.row + row_offset) % 3;
            for lane_offset in 0..3u8 {
                let lane = (preferred.lane + lane_offset) % 3;
                if !occupied[usize::from(row)][usize::from(lane)] {
                    selected = Some(FormationPosition { row, lane });
                    break;
                }
            }
            if selected.is_some() {
                break;
            }
        }
        let position = selected.unwrap_or(FormationPosition {
            row: ((index / 3) % 3) as u8,
            lane: (index % 3) as u8,
        });
        occupied[usize::from(position.row)][usize::from(position.lane)] = true;
        unit.position = position;
    }
}

fn select_target_index(
    targets: &[Combatant],
    attacker: &Combatant,
    prioritize_guardian: bool,
) -> Option<usize> {
    targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.current_health > 0)
        .min_by_key(|(_, target)| {
            (
                if prioritize_guardian && target.class == Some(UnitClass::Guardian) {
                    0u8
                } else {
                    1u8
                },
                attacker.position.lane.abs_diff(target.position.lane),
                target.position.row,
                target.current_health.saturating_mul(100) / target.max_health.max(1),
                target.id,
            )
        })
        .map(|(index, _)| index)
}

fn build_enemy_party(wave: u32, boss_wave: bool, elite: bool) -> Vec<Combatant> {
    let extra = ((wave.saturating_sub(1) / 3).min(3)) as usize;
    let count = 2 + extra + if elite { 1 } else { 0 };
    let names = [
        "Thicket Slime",
        "Bramble Bat",
        "Glow Wisp",
        "Rootling",
        "Mossling",
    ];
    (0..count)
        .map(|index| {
            let boss = boss_wave && index == 0;
            let base_health = if boss {
                30u32.saturating_add(wave.saturating_mul(3))
            } else {
                8u32.saturating_add(wave.saturating_mul(2))
            };
            let base_health = if elite && !boss {
                base_health.saturating_mul(5) / 4
            } else {
                base_health
            };
            let attack = if boss {
                4u32.saturating_add(wave / 3)
            } else {
                2u32.saturating_add(wave / 5)
                    .saturating_add(if elite { 1 } else { 0 })
            };
            Combatant {
                id: u64::MAX.saturating_sub(index as u64),
                name: if boss {
                    "Mosswood Sentinel".to_string()
                } else {
                    names[index % names.len()].to_string()
                },
                class: None,
                position: FormationPosition::default(),
                traits: Vec::new(),
                imprints: Vec::new(),
                attack,
                max_health: base_health,
                current_health: base_health,
                initiative: if boss { 7 } else { 4 + (index % 2) as u8 },
                boss,
            }
        })
        .collect()
}

fn is_jackpot(board: &[[UnitClass; BOARD_SIZE]; BOARD_SIZE]) -> bool {
    board.iter().flatten().all(|class| *class == board[0][0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(seed: u64) -> GameState {
        GameState::new(seed, "test-run")
    }

    fn combatant(id: u64, class: Option<UnitClass>, row: u8, lane: u8) -> Combatant {
        Combatant {
            id,
            name: format!("Test {id}"),
            class,
            position: FormationPosition { row, lane },
            traits: Vec::new(),
            imprints: Vec::new(),
            attack: 4,
            max_health: 10,
            current_health: 10,
            initiative: 5,
            boss: false,
        }
    }

    fn set_route(game: &mut GameState, kind: RouteNodeKind) {
        game.phase = RunPhase::Intermission;
        game.pending_event = None;
        game.pending_route = Some(vec![RouteOption {
            id: format!("test-route-{}", game.wave),
            kind,
            title: "Test route".to_string(),
            description: "A test path option.".to_string(),
        }]);
    }

    fn set_journey_event(game: &mut GameState, kind: JourneyEventKind) {
        game.phase = RunPhase::Intermission;
        game.pending_event = Some(JourneyEvent {
            id: format!("test-event-{}", game.wave),
            wave: game.wave,
            kind,
            title: "Test encounter".to_string(),
            description: "A test encounter with two choices.".to_string(),
            choices: vec![
                JourneyChoice {
                    label: "Choice A".to_string(),
                    description: "First effect".to_string(),
                },
                JourneyChoice {
                    label: "Choice B".to_string(),
                    description: "Second effect".to_string(),
                },
            ],
        });
    }

    #[test]
    fn board_has_eight_paylines() {
        assert_eq!(LINES.len(), 8);
    }

    #[test]
    fn same_seed_repeats_spin_board() {
        let mut a = run(42);
        let mut b = run(42);
        assert_eq!(a.spin().unwrap().board, b.spin().unwrap().board);
    }

    #[test]
    fn spin_consumes_incremental_gold_and_spin_count() {
        let mut game = run(7);
        let first = game.spin().unwrap();
        assert_eq!(first.cost, 100);
        assert_eq!(game.gold, 400 + first.gold_awarded);
        assert_eq!(game.spins_remaining, 5);
        assert_eq!(game.spin_cost(), 150);
        assert_eq!(game.next_spin_cost, 150);
    }

    #[test]
    fn all_nine_equal_is_jackpot_and_pays_all_lines() {
        let mut game = run(9);
        game.board = [[UnitClass::Mage; 3]; 3];
        assert!(is_jackpot(&game.board));
        let wins = game.resolve_lines();
        assert_eq!(wins.len(), 8);
        assert_eq!(game.units.len(), 9);
    }

    #[test]
    fn cannot_spin_when_army_is_over_capacity() {
        let mut game = run(11);
        game.unit_limit = 0;
        assert_eq!(game.spin(), Err(GameError::UnitCapacityReached));
    }

    #[test]
    fn nudge_is_once_per_wave_and_checks_bounds() {
        let mut game = run(15);
        game.spin().unwrap();
        assert!(game.nudge(3, 1).is_err());
        game.nudge(1, 1).unwrap();
        assert_eq!(game.nudge(1, -1), Err(GameError::NudgeSpent));
    }

    #[test]
    fn absorb_consumes_donor_and_levels_target() {
        let mut game = run(20);
        let target = game.units[0].id;
        let donor = game.spawn_unit(UnitClass::Archer);
        let donor_id = donor.id;
        game.units.push(donor);
        let count = game.units.len();
        game.absorb(target, donor_id).unwrap();
        assert_eq!(game.units.len(), count - 1);
        let upgraded = game.units.iter().find(|u| u.id == target).unwrap();
        assert_eq!(upgraded.absorb_level, 1);
        assert!(upgraded.imprint.is_some());
    }

    #[test]
    fn absorb_rejects_self_and_locked_donor() {
        let mut game = run(21);
        let id = game.units[0].id;
        assert_eq!(game.absorb(id, id), Err(GameError::SameUnit));
        let donor = game.spawn_unit(UnitClass::Rogue);
        let donor_id = donor.id;
        game.units.push(donor);
        game.units.last_mut().unwrap().locked = true;
        assert_eq!(game.absorb(id, donor_id), Err(GameError::DonorLocked));
    }

    #[test]
    fn promotion_is_required_at_threshold_and_choice_is_validated() {
        let mut game = run(22);
        let target = game.units[0].id;
        for _ in 0..5 {
            let donor = game.spawn_unit(UnitClass::Archer);
            let id = donor.id;
            game.units.push(donor);
            game.absorb(target, id).unwrap();
        }
        let unit = game.units.iter().find(|u| u.id == target).unwrap();
        assert!(unit.pending_promotion);
        assert_eq!(
            game.choose_promotion(target, "not-a-class"),
            Err(GameError::InvalidPromotion)
        );
        game.choose_promotion(target, "Warden").unwrap();
        assert!(
            !game
                .units
                .iter()
                .find(|u| u.id == target)
                .unwrap()
                .pending_promotion
        );
    }

    #[test]
    fn battle_and_next_wave_follow_state_machine() {
        let mut game = run(23);
        let report = game.battle().unwrap();
        assert_eq!(report.wave, 1);
        assert_eq!(game.phase, RunPhase::Intermission);
        assert!(game.pending_event.is_some());
        game.resolve_journey_event(0).unwrap();
        game.choose_route(0).unwrap();
        game.next_wave().unwrap();
        assert_eq!(game.wave, 2);
        assert_eq!(game.spins_remaining, 6);
        assert_eq!(game.phase, RunPhase::Preparation);
        assert_eq!(game.next_spin_cost, 100);
    }

    #[test]
    fn boss_wave_offers_core_when_won() {
        let mut game = run(24);
        game.wave = 5;
        for _ in 0..4 {
            let donor = game.spawn_unit(UnitClass::Mage);
            game.units.push(donor);
        }
        game.units.iter_mut().for_each(|u| {
            u.attack = 100;
            u.health = 100;
        });
        let report = game.battle().unwrap();
        assert!(report.boss);
        assert!(report.victory);
        assert!(game.core_offer.is_some());
        game.choose_core(2).unwrap();
        assert_eq!(game.unit_limit, 6);
        game.resolve_journey_event(1).unwrap();
        game.choose_route(0).unwrap();
        assert!(game.next_wave().is_ok());
    }

    #[test]
    fn shop_checks_gold_and_applies_healing() {
        let mut game = run(25);
        game.phase = RunPhase::Intermission;
        game.hearts = 3;
        game.buy_item(ItemKind::HealingPotion).unwrap();
        assert_eq!(game.hearts, 4);
        assert_eq!(game.gold, 425);
    }

    #[test]
    fn absorption_is_available_between_waves() {
        let mut game = run(27);
        game.phase = RunPhase::Intermission;
        let target = game.units[0].id;
        let donor = game.spawn_unit(UnitClass::Rogue);
        let donor_id = donor.id;
        game.units.push(donor);
        assert!(game.absorb(target, donor_id).is_ok());
    }

    #[test]
    fn invalid_core_selection_does_not_consume_offer() {
        let mut game = run(28);
        game.phase = RunPhase::Intermission;
        game.core_offer = Some([CoreKind::Fortune, CoreKind::Might, CoreKind::Command]);
        assert_eq!(game.choose_core(9), Err(GameError::InvalidCoreChoice));
        assert!(game.core_offer.is_some());
    }

    #[test]
    fn lost_run_rejects_future_spins() {
        let mut game = run(26);
        game.hearts = 1;
        game.units.clear();
        game.battle().unwrap();
        assert_eq!(game.phase, RunPhase::Lost);
        assert_eq!(game.spin(), Err(GameError::RunEnded));
    }

    #[test]
    fn boss_core_offer_must_be_resolved_before_next_wave() {
        let mut game = run(29);
        game.wave = 5;
        for _ in 0..4 {
            let donor = game.spawn_unit(UnitClass::Mage);
            game.units.push(donor);
        }
        game.units.iter_mut().for_each(|u| {
            u.attack = 100;
            u.health = 100;
        });
        game.battle().unwrap();
        assert_eq!(game.next_wave(), Err(GameError::CoreChoiceRequired));
        game.choose_core(0).unwrap();
        game.resolve_journey_event(1).unwrap();
        game.choose_route(0).unwrap();
        assert!(game.next_wave().is_ok());
    }
    #[test]
    fn battle_generates_deterministic_timeline_for_same_seed() {
        let mut a = run(301);
        let mut b = run(301);
        let left = a.battle().unwrap();
        let right = b.battle().unwrap();
        assert_eq!(left, right);
        assert!(
            left.events
                .iter()
                .any(|event| event.kind == BattleEventKind::AllyAttack)
        );
        assert_eq!(
            left.events.last().unwrap().kind,
            BattleEventKind::BattleEnded
        );
    }

    #[test]
    fn defeat_removes_fallen_allies_and_records_their_loss() {
        let mut game = run(302);
        game.units.truncate(1);
        game.units[0].attack = 1;
        game.units[0].health = 1;
        let report = game.battle().unwrap();
        assert!(!report.victory);
        assert!(
            report
                .events
                .iter()
                .any(|event| event.kind == BattleEventKind::AllyDefeated)
        );
        assert!(game.units.is_empty());
    }

    #[test]
    fn guardian_is_targeted_before_backline_units() {
        let mut game = run(303);
        let guardian_id = game.units[0].id;
        game.units[0].attack = 1;
        let mut archer = game.spawn_unit(UnitClass::Archer);
        archer.attack = 1;
        let archer_id = archer.id;
        game.units.push(archer);
        game.battle().unwrap();
        let first_enemy_attack = game
            .last_battle
            .as_ref()
            .unwrap()
            .events
            .iter()
            .find(|event| event.kind == BattleEventKind::EnemyAttack)
            .unwrap();
        assert_eq!(first_enemy_attack.target_id, guardian_id);
        assert_ne!(first_enemy_attack.target_id, archer_id);
    }

    #[test]
    fn cleric_emits_healing_events_when_an_ally_is_wounded() {
        let mut game = run(304);
        let guardian = &mut game.units[0];
        guardian.current_health = Some(5);
        let cleric = game.spawn_unit(UnitClass::Cleric);
        game.units.push(cleric);
        let report = game.battle().unwrap();
        assert!(
            report
                .events
                .iter()
                .any(|event| event.kind == BattleEventKind::UnitHealed)
        );
    }

    #[test]
    fn next_wave_restores_a_small_amount_of_survivor_health() {
        let mut game = run(305);
        let unit = game.units.first_mut().unwrap();
        unit.health = 20;
        unit.current_health = Some(5);
        set_route(&mut game, RouteNodeKind::Battle);
        game.choose_route(0).unwrap();
        game.next_wave().unwrap();
        assert_eq!(game.units[0].current_health, Some(7));
    }

    #[test]
    fn cache_choice_grants_gold_and_persists_the_outcome() {
        let mut game = run(501);
        set_journey_event(&mut game, JourneyEventKind::LostCache);
        game.resolve_journey_event(0).unwrap();
        assert_eq!(game.gold, 570);
        assert!(game.pending_event.is_none());
        assert_eq!(game.event_history.last().unwrap().choice_index, 0);
    }

    #[test]
    fn shrine_choice_heals_survivors_and_charges_the_declared_cost() {
        let mut game = run(502);
        game.units[0].health = 20;
        game.units[0].current_health = Some(4);
        set_journey_event(&mut game, JourneyEventKind::MoonwellShrine);
        game.resolve_journey_event(0).unwrap();
        assert_eq!(game.gold, 440);
        assert_eq!(game.units[0].current_health, Some(8));
    }

    #[test]
    fn shrine_blessing_increases_every_survivors_attack() {
        let mut game = run(503);
        let before = game.units[0].attack;
        set_journey_event(&mut game, JourneyEventKind::MoonwellShrine);
        game.resolve_journey_event(1).unwrap();
        assert_eq!(game.units[0].attack, before + 2);
    }

    #[test]
    fn merchant_purchase_spends_gold_and_adds_the_item() {
        let mut game = run(504);
        set_journey_event(&mut game, JourneyEventKind::TravellingMerchant);
        game.resolve_journey_event(0).unwrap();
        assert_eq!(game.gold, 420);
        assert!(game.items.contains(&ItemKind::SharpeningStone));
    }

    #[test]
    fn wounded_ranger_can_join_when_capacity_allows() {
        let mut game = run(505);
        let count = game.units.len();
        set_journey_event(&mut game, JourneyEventKind::WoundedRanger);
        game.resolve_journey_event(0).unwrap();
        assert_eq!(game.units.len(), count + 1);
        assert_eq!(game.gold, 450);
    }

    #[test]
    fn bandit_standoff_trades_one_heart_for_gold() {
        let mut game = run(506);
        set_journey_event(&mut game, JourneyEventKind::BanditAmbush);
        game.resolve_journey_event(1).unwrap();
        assert_eq!(game.gold, 590);
        assert_eq!(game.hearts, 4);
    }

    #[test]
    fn failed_event_purchase_keeps_encounter_open_without_partial_mutation() {
        let mut game = run(507);
        game.gold = 0;
        set_journey_event(&mut game, JourneyEventKind::TravellingMerchant);
        assert_eq!(game.resolve_journey_event(0), Err(GameError::NotEnoughGold));
        assert_eq!(game.gold, 0);
        assert!(game.pending_event.is_some());
        assert!(game.event_history.is_empty());
    }

    #[test]
    fn full_roster_cannot_recruit_from_wounded_ranger() {
        let mut game = run(508);
        while game.units.len() < game.unit_limit {
            let donor = game.spawn_unit(UnitClass::Archer);
            game.units.push(donor);
        }
        let gold_before = game.gold;
        set_journey_event(&mut game, JourneyEventKind::WoundedRanger);
        assert_eq!(
            game.resolve_journey_event(0),
            Err(GameError::UnitCapacityReached)
        );
        assert_eq!(game.gold, gold_before);
        assert_eq!(game.units.len(), game.unit_limit);
        assert!(game.pending_event.is_some());
    }

    #[test]
    fn legacy_intermission_save_migrates_to_a_pending_event_once() {
        let mut game = run(701);
        game.battle().unwrap();
        assert_eq!(game.phase, RunPhase::Intermission);

        let mut value = serde_json::to_value(game).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert("ruleset_version".to_string(), serde_json::json!(1));
        for key in [
            "pending_event",
            "pending_route",
            "current_route",
            "route_history",
        ] {
            object.remove(key);
        }
        let mut restored: GameState = serde_json::from_value(value).unwrap();
        assert!(restored.pending_event.is_none());
        assert!(restored.pending_route.is_none());

        assert!(restored.migrate_legacy_state());
        let migrated_event = restored.pending_event.clone().unwrap();
        assert_eq!(restored.ruleset_version, 4);
        assert!(restored.pending_route.is_none());
        assert!(!restored.migrate_legacy_state());
        assert_eq!(restored.pending_event, Some(migrated_event));
    }

    #[test]
    fn legacy_intermission_with_resolved_event_migrates_to_route_choice() {
        let mut game = run(702);
        game.battle().unwrap();
        game.resolve_journey_event(0).unwrap();
        let mut value = serde_json::to_value(game).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert("ruleset_version".to_string(), serde_json::json!(1));
        for key in [
            "pending_event",
            "pending_route",
            "current_route",
            "route_history",
        ] {
            object.remove(key);
        }
        let mut restored: GameState = serde_json::from_value(value).unwrap();
        assert!(restored.pending_event.is_none());
        assert!(restored.pending_route.is_none());

        assert!(restored.migrate_legacy_state());
        assert!(restored.pending_event.is_none());
        assert_eq!(restored.ruleset_version, 4);
        let options = restored.pending_route.as_ref().unwrap();
        assert_eq!(options.len(), 3);
        assert!(!restored.migrate_legacy_state());
    }

    #[test]
    fn legacy_preparation_save_migrates_without_inventing_an_event_or_route() {
        let mut game = run(703);
        game.ruleset_version = 1;
        assert!(game.migrate_legacy_state());
        assert_eq!(game.ruleset_version, 4);
        assert!(game.pending_event.is_none());
        assert!(game.pending_route.is_none());
        assert!(!game.migrate_legacy_state());
    }

    #[test]
    fn formation_places_roles_in_distinct_front_middle_and_back_slots() {
        let mut game = run(801);
        for class in [
            UnitClass::Beast,
            UnitClass::Rogue,
            UnitClass::Archer,
            UnitClass::Mage,
            UnitClass::Cleric,
        ] {
            let unit = game.spawn_unit(class);
            game.units.push(unit);
        }
        let report = game.battle().unwrap();
        let position_for = |class| {
            report
                .allies
                .iter()
                .find(|snapshot| snapshot.class == Some(class))
                .unwrap()
                .position
                .unwrap()
        };
        assert_eq!(
            position_for(UnitClass::Guardian),
            FormationPosition { row: 0, lane: 1 }
        );
        assert_eq!(
            position_for(UnitClass::Beast),
            FormationPosition { row: 0, lane: 0 }
        );
        assert_eq!(
            position_for(UnitClass::Rogue),
            FormationPosition { row: 1, lane: 2 }
        );
        assert_eq!(
            position_for(UnitClass::Archer),
            FormationPosition { row: 2, lane: 0 }
        );
        assert_eq!(
            position_for(UnitClass::Mage),
            FormationPosition { row: 2, lane: 1 }
        );
        assert_eq!(
            position_for(UnitClass::Cleric),
            FormationPosition { row: 2, lane: 2 }
        );
        let unique: std::collections::HashSet<(u8, u8)> = report
            .allies
            .iter()
            .map(|snapshot| {
                let position = snapshot.position.unwrap();
                (position.row, position.lane)
            })
            .collect();
        assert_eq!(unique.len(), report.allies.len());
    }

    #[test]
    fn target_selection_prefers_same_lane_then_the_frontmost_enemy() {
        let attacker = combatant(1, Some(UnitClass::Archer), 2, 0);
        let targets = vec![
            combatant(10, None, 0, 2),
            combatant(11, None, 2, 0),
            combatant(12, None, 0, 0),
        ];
        assert_eq!(select_target_index(&targets, &attacker, false), Some(2));
    }

    #[test]
    fn guardian_taunt_overrides_lane_distance_and_row() {
        let attacker = combatant(1, None, 0, 2);
        let targets = vec![
            combatant(10, Some(UnitClass::Archer), 0, 2),
            combatant(11, Some(UnitClass::Guardian), 2, 0),
        ];
        assert_eq!(select_target_index(&targets, &attacker, true), Some(1));
        assert_eq!(select_target_index(&targets, &attacker, false), Some(0));
    }

    #[test]
    fn stout_trait_adds_real_persistent_max_health_at_recruitment() {
        let mut found = false;
        for seed in 1..=64 {
            let game = run(seed);
            let unit = &game.units[0];
            if unit.traits.contains(&UnitTrait::Stout) {
                assert!(unit.health >= UnitClass::Guardian.base_stats().1 + 3);
                found = true;
                break;
            }
        }
        assert!(
            found,
            "the deterministic seed sample must include a Stout recruit"
        );
    }

    #[test]
    fn new_units_receive_one_deterministic_random_trait() {
        let mut a = run(901);
        let mut b = run(901);
        assert_eq!(a.units[0].traits.len(), 1);
        assert_eq!(a.units[0].traits, b.units[0].traits);
        let a_unit = a.spawn_unit(UnitClass::Mage);
        let b_unit = b.spawn_unit(UnitClass::Mage);
        assert_eq!(a_unit.traits, b_unit.traits);
        assert!(a_unit.imprints.is_empty());
    }

    #[test]
    fn absorption_inherits_a_typed_imprint_and_unique_donor_trait() {
        let mut game = run(902);
        let target_id = game.units[0].id;
        game.units[0].traits = vec![UnitTrait::Brutal];
        let mut donor = game.spawn_unit(UnitClass::Mage);
        donor.traits = vec![UnitTrait::Swift];
        let donor_trait = donor.traits[0];
        let donor_id = donor.id;
        game.units.push(donor);

        game.absorb(target_id, donor_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(
            target.imprints,
            vec![UnitImprintSlot {
                kind: UnitImprint::Spellpower,
                rank: 1
            }]
        );
        assert!(target.traits.contains(&donor_trait));
        assert_eq!(target.traits.len(), 2);
        assert!(game.units.iter().all(|unit| unit.id != donor_id));
    }

    #[test]
    fn imprint_duplicates_rank_up_and_new_slots_unlock_at_absorption_thresholds() {
        let mut game = run(903);
        let target_id = game.units[0].id;
        game.units[0].absorb_level = 4;
        game.units[0].imprints = vec![UnitImprintSlot {
            kind: UnitImprint::Fortify,
            rank: 1,
        }];

        let duplicate = game.spawn_unit(UnitClass::Guardian);
        let duplicate_id = duplicate.id;
        game.units.push(duplicate);
        game.absorb(target_id, duplicate_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.absorb_level, 5);
        assert_eq!(target.imprints[0].rank, 2);
        assert_eq!(imprint_slot_capacity(target.absorb_level), 2);

        game.choose_promotion(target_id, "Warden").unwrap();
        let new_donor = game.spawn_unit(UnitClass::Cleric);
        let new_donor_id = new_donor.id;
        game.units.push(new_donor);
        game.absorb(target_id, new_donor_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert!(
            target
                .imprints
                .iter()
                .any(|slot| slot.kind == UnitImprint::Mending && slot.rank == 1)
        );

        game.units
            .iter_mut()
            .find(|unit| unit.id == target_id)
            .unwrap()
            .absorb_level = 11;
        let third = game.spawn_unit(UnitClass::Rogue);
        let third_id = third.id;
        game.units.push(third);
        game.absorb(target_id, third_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.absorb_level, 12);
        assert_eq!(imprint_slot_capacity(target.absorb_level), 3);
        assert!(
            target
                .imprints
                .iter()
                .any(|slot| slot.kind == UnitImprint::Critical)
        );
        assert!(target.pending_promotion);
        game.choose_promotion(target_id, "Vanguard").unwrap();
        assert_eq!(
            game.units
                .iter()
                .find(|unit| unit.id == target_id)
                .unwrap()
                .promotion_path
                .len(),
            2
        );
    }

    #[test]
    fn traits_and_imprints_apply_their_documented_battle_modifiers() {
        let actor = Combatant {
            id: 1,
            name: "Trait bearer".to_string(),
            class: Some(UnitClass::Mage),
            position: FormationPosition { row: 2, lane: 1 },
            traits: vec![UnitTrait::Brutal, UnitTrait::Swift],
            imprints: vec![
                UnitImprintSlot {
                    kind: UnitImprint::Pierce,
                    rank: 1,
                },
                UnitImprintSlot {
                    kind: UnitImprint::Critical,
                    rank: 2,
                },
                UnitImprintSlot {
                    kind: UnitImprint::Fury,
                    rank: 1,
                },
            ],
            attack: 5,
            max_health: 10,
            current_health: 10,
            initiative: 12,
            boss: false,
        };
        let healthy_target = combatant(2, None, 0, 1);
        let wounded_target = Combatant {
            current_health: 4,
            ..healthy_target.clone()
        };

        assert_eq!(trait_attack_bonus(&actor.traits), 2);
        assert_eq!(trait_initiative_bonus(&actor.traits), 2);
        assert_eq!(imprint_attack_bonus(&actor, &healthy_target, 3), 6);
        assert_eq!(imprint_attack_bonus(&actor, &wounded_target, 3), 5);
        assert_eq!(trait_damage_reduction(&[UnitTrait::Guarded]), 1);
        assert_eq!(
            imprint_rank_bonus(&actor.imprints, UnitImprint::Critical, 1),
            2
        );
    }

    #[test]
    fn inheriting_stout_adds_health_to_the_existing_keeper() {
        let mut game = run(905);
        let target_id = game.units[0].id;
        {
            let target = &mut game.units[0];
            target.health = 40;
            target.current_health = Some(18);
            target.traits = vec![UnitTrait::Brutal];
        }
        let mut donor = game.spawn_unit(UnitClass::Mage);
        donor.health = 24;
        donor.traits = vec![UnitTrait::Stout];
        let donor_id = donor.id;
        game.units.push(donor);

        let expected_absorb_health = 24u32 / 6;
        game.absorb(target_id, donor_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.health, 40 + expected_absorb_health + 3);
        assert_eq!(target.current_health, Some(18 + expected_absorb_health + 3));
        assert!(target.traits.contains(&UnitTrait::Stout));
    }

    #[test]
    fn spellpower_imprint_grants_splash_to_non_mage_units() {
        let mut game = run(906);
        let unit = game.units.first_mut().unwrap();
        unit.attack = 1;
        unit.health = 100;
        unit.current_health = None;
        unit.imprints = vec![UnitImprintSlot {
            kind: UnitImprint::Spellpower,
            rank: 1,
        }];
        let report = game.battle().unwrap();
        assert!(report.events.iter().any(|event| {
            event.kind == BattleEventKind::AllyAttack
                && event.actor.contains("(spell)")
                && event.actor.starts_with("Guardian")
        }));
    }

    #[test]
    fn mending_imprint_grants_healing_to_non_cleric_units() {
        let mut game = run(907);
        let unit = game.units.first_mut().unwrap();
        unit.attack = 1;
        unit.health = 40;
        unit.current_health = Some(12);
        unit.imprints = vec![UnitImprintSlot {
            kind: UnitImprint::Mending,
            rank: 2,
        }];
        let unit_id = unit.id;
        let report = game.battle().unwrap();
        assert!(report.events.iter().any(|event| {
            event.kind == BattleEventKind::UnitHealed
                && event.actor_id == unit_id
                && event.amount >= 2
        }));
    }

    #[test]
    fn v2_saves_gain_traits_and_typed_imprints_without_rerolling_on_second_migration() {
        let mut game = run(904);
        game.units[0].traits.clear();
        game.units[0].imprint = Some("Pierce".to_string());
        game.units[0].imprints.clear();
        game.ruleset_version = 2;

        assert!(game.migrate_legacy_state());
        assert_eq!(game.ruleset_version, 4);
        assert_eq!(game.units[0].traits.len(), 1);
        assert_eq!(
            game.units[0].imprints,
            vec![UnitImprintSlot {
                kind: UnitImprint::Pierce,
                rank: 1
            }]
        );
        let trait_after_migration = game.units[0].traits.clone();
        let imprint_after_migration = game.units[0].imprints.clone();
        assert!(!game.migrate_legacy_state());
        assert_eq!(game.units[0].traits, trait_after_migration);
        assert_eq!(game.units[0].imprints, imprint_after_migration);
    }

    #[test]
    fn legacy_level_twelve_save_without_first_promotion_can_complete_both_tiers() {
        let mut game = run(1005);
        let unit = game.units.first_mut().unwrap();
        unit.absorb_level = 12;
        unit.pending_promotion = true;
        unit.promotion = None;
        unit.promotion_path.clear();
        unit.promotion_options = ["Warden".to_string(), "Bulwark".to_string()];
        game.ruleset_version = 3;

        assert!(game.migrate_legacy_state());
        let id = game.units[0].id;
        assert_eq!(
            game.units[0].promotion_options,
            ["Warden".to_string(), "Bulwark".to_string()]
        );
        game.choose_promotion(id, "Warden").unwrap();
        assert!(game.units[0].pending_promotion);
        assert_eq!(
            game.units[0].promotion_options,
            ["Vanguard".to_string(), "Sentinel".to_string()]
        );
        game.choose_promotion(id, "Vanguard").unwrap();
        assert!(!game.units[0].pending_promotion);
        assert_eq!(
            game.units[0].promotion_path,
            vec![PromotionNode::Warden, PromotionNode::Vanguard]
        );
    }

    #[test]
    fn pending_promotion_cannot_be_consumed_as_a_donor() {
        let mut game = run(1006);
        let target_id = game.units[0].id;
        let mut donor = game.spawn_unit(UnitClass::Mage);
        donor.pending_promotion = true;
        donor.absorb_level = 5;
        let donor_id = donor.id;
        game.units.push(donor);

        let count_before = game.units.len();
        assert_eq!(
            game.absorb(target_id, donor_id),
            Err(GameError::PromotionChoiceRequired)
        );
        assert_eq!(game.units.len(), count_before);
        assert!(game.units.iter().any(|unit| unit.id == donor_id));
    }

    #[test]
    fn promotion_path_second_tier_depends_on_first_tier_choice() {
        let mut game = run(1001);
        let target_id = game.units[0].id;
        game.units[0].absorb_level = 4;
        let donor = game.spawn_unit(UnitClass::Mage);
        let donor_id = donor.id;
        game.units.push(donor);

        game.absorb(target_id, donor_id).unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.absorb_level, 5);
        assert!(target.pending_promotion);
        assert_eq!(
            target.promotion_options,
            ["Warden".to_string(), "Bulwark".to_string()]
        );

        let health_before = target.health;
        game.choose_promotion(target_id, "Warden").unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.promotion_path, vec![PromotionNode::Warden]);
        assert_eq!(target.promotion.as_deref(), Some("Warden"));
        assert_eq!(target.health, health_before + 8);

        game.units
            .iter_mut()
            .find(|unit| unit.id == target_id)
            .unwrap()
            .absorb_level = 11;
        let donor = game.spawn_unit(UnitClass::Archer);
        let donor_id = donor.id;
        game.units.push(donor);
        game.absorb(target_id, donor_id).unwrap();

        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(target.absorb_level, 12);
        assert!(target.pending_promotion);
        assert_eq!(
            target.promotion_options,
            ["Vanguard".to_string(), "Sentinel".to_string()]
        );
        let attack_before = target.attack;
        let health_before_second_tier = target.health;
        game.choose_promotion(target_id, "Sentinel").unwrap();
        let target = game.units.iter().find(|unit| unit.id == target_id).unwrap();
        assert_eq!(
            target.promotion_path,
            vec![PromotionNode::Warden, PromotionNode::Sentinel]
        );
        assert_eq!(target.health, health_before_second_tier + 10);
        assert_eq!(target.attack, attack_before);
        assert!(!target.pending_promotion);
    }

    #[test]
    fn second_tier_choices_are_branch_specific_and_invalid_branches_are_rejected() {
        assert_eq!(
            second_promotion_choices(PromotionNode::Warden),
            Some([PromotionNode::Vanguard, PromotionNode::Sentinel])
        );
        assert_eq!(
            second_promotion_choices(PromotionNode::Bulwark),
            Some([PromotionNode::Aegis, PromotionNode::Stonewall])
        );
        assert_eq!(
            second_promotion_choices(PromotionNode::Pathfinder),
            Some([PromotionNode::Windrunner, PromotionNode::Trailblazer])
        );
        assert_eq!(
            second_promotion_choices(PromotionNode::Arcanist),
            Some([PromotionNode::Runesmith, PromotionNode::Spellweaver])
        );
        assert_eq!(
            second_promotion_choices(PromotionNode::DireBeast),
            Some([PromotionNode::Stalker, PromotionNode::Packlord])
        );
        assert_eq!(second_promotion_choices(PromotionNode::Vanguard), None);

        let mut game = run(1002);
        let id = game.units[0].id;
        game.units[0].absorb_level = 5;
        game.units[0].pending_promotion = true;
        assert_eq!(
            game.choose_promotion(id, "Sentinel"),
            Err(GameError::InvalidPromotion)
        );
        game.choose_promotion(id, "Bulwark").unwrap();
        game.units[0].absorb_level = 12;
        game.units[0].pending_promotion = true;
        assert_eq!(
            game.choose_promotion(id, "Vanguard"),
            Err(GameError::InvalidPromotion)
        );
        assert!(game.units[0].pending_promotion);
    }

    #[test]
    fn pending_promotion_blocks_absorption_and_wave_progression() {
        let mut game = run(1003);
        let target_id = game.units[0].id;
        game.units[0].absorb_level = 5;
        game.units[0].pending_promotion = true;
        game.units[0].promotion_options = ["Warden".to_string(), "Bulwark".to_string()];
        let donor = game.spawn_unit(UnitClass::Archer);
        let donor_id = donor.id;
        game.units.push(donor);
        let count_before = game.units.len();
        assert_eq!(
            game.absorb(target_id, donor_id),
            Err(GameError::PromotionChoiceRequired)
        );
        assert_eq!(game.units.len(), count_before);
        game.phase = RunPhase::Intermission;
        assert_eq!(game.next_wave(), Err(GameError::PromotionChoiceRequired));
        game.choose_promotion(target_id, "Warden").unwrap();
        assert_eq!(game.next_wave(), Err(GameError::JourneyRouteRequired));
    }

    #[test]
    fn v3_save_migrates_legacy_promotion_to_typed_path_and_second_tier_options() {
        let mut game = run(1004);
        let unit = game.units.first_mut().unwrap();
        unit.absorb_level = 12;
        unit.promotion = Some("Warden".to_string());
        unit.promotion_path.clear();
        unit.pending_promotion = true;
        unit.promotion_options = ["Warden".to_string(), "Bulwark".to_string()];
        game.ruleset_version = 3;

        assert!(game.migrate_legacy_state());
        let unit = game.units.first().unwrap();
        assert_eq!(game.ruleset_version, 4);
        assert_eq!(unit.promotion_path, vec![PromotionNode::Warden]);
        assert_eq!(
            unit.promotion_options,
            ["Vanguard".to_string(), "Sentinel".to_string()]
        );
        assert!(unit.pending_promotion);
        assert!(!game.migrate_legacy_state());
    }

    #[test]
    fn battle_report_captures_authoritative_starting_formations() {
        let mut game = run(607);
        let starting_units = game.units.clone();
        let report = game.battle().unwrap();
        assert_eq!(report.allies.len(), starting_units.len());
        assert!(!report.enemies.is_empty());
        for unit in starting_units {
            let snapshot = report
                .allies
                .iter()
                .find(|snapshot| snapshot.id == unit.id)
                .unwrap();
            assert_eq!(snapshot.max_health, unit.health);
            assert_eq!(
                snapshot.current_health,
                unit.current_health.unwrap_or(unit.health)
            );
            assert_eq!(snapshot.class, Some(unit.class));
        }
    }

    #[test]
    fn legacy_save_without_event_route_and_battle_snapshot_fields_loads() {
        let mut game = run(608);
        game.battle().unwrap();
        let mut value = serde_json::to_value(game).unwrap();
        let object = value.as_object_mut().unwrap();
        for key in [
            "pending_event",
            "event_history",
            "pending_route",
            "current_route",
            "route_history",
        ] {
            object.remove(key);
        }
        let battle = object
            .get_mut("last_battle")
            .and_then(serde_json::Value::as_object_mut)
            .unwrap();
        for key in ["route", "allies", "enemies"] {
            battle.remove(key);
        }
        let restored: GameState = serde_json::from_value(value).unwrap();
        assert!(restored.pending_event.is_none());
        assert!(restored.event_history.is_empty());
        assert!(restored.pending_route.is_none());
        assert!(restored.current_route.is_none());
        assert!(restored.route_history.is_empty());
        let report = restored.last_battle.unwrap();
        assert!(report.route.is_none());
        assert!(report.allies.is_empty());
        assert!(report.enemies.is_empty());
    }

    #[test]
    fn boss_telegraph_identifies_the_actual_target_and_lane() {
        let mut game = run(803);
        game.wave = 5;
        for unit in &mut game.units {
            unit.attack = 1;
            unit.health = 100;
            unit.current_health = None;
        }
        for class in [
            UnitClass::Archer,
            UnitClass::Mage,
            UnitClass::Rogue,
            UnitClass::Cleric,
        ] {
            let mut unit = game.spawn_unit(class);
            unit.attack = 1;
            unit.health = 100;
            unit.current_health = None;
            game.units.push(unit);
        }
        let report = game.battle().unwrap();
        let telegraph = report
            .events
            .iter()
            .find(|event| event.kind == BattleEventKind::BossTelegraph)
            .expect("boss timeline must telegraph a target");
        assert_ne!(telegraph.target_id, 0);
        let target = report
            .allies
            .iter()
            .find(|unit| unit.id == telegraph.target_id)
            .unwrap();
        let position = target.position.unwrap();
        assert!(
            telegraph
                .target
                .contains(&format!("lane {}", position.lane + 1))
        );
        assert!(telegraph.remaining_health <= target.current_health);
    }

    #[test]
    fn old_battle_snapshots_without_positions_remain_readable() {
        let mut game = run(802);
        let mut value = serde_json::to_value(game.battle().unwrap()).unwrap();
        let battle = value.as_object_mut().unwrap();
        for team in ["allies", "enemies"] {
            if let Some(units) = battle
                .get_mut(team)
                .and_then(serde_json::Value::as_array_mut)
            {
                for unit in units {
                    unit.as_object_mut().unwrap().remove("position");
                }
            }
        }
        let restored: BattleReport = serde_json::from_value(value).unwrap();
        assert!(restored.allies.iter().all(|unit| unit.position.is_none()));
        assert!(restored.enemies.iter().all(|unit| unit.position.is_none()));
    }

    #[test]
    fn route_fork_is_seeded_and_has_three_distinct_options() {
        let mut a = run(601);
        let mut b = run(601);
        a.battle().unwrap();
        b.battle().unwrap();
        a.resolve_journey_event(0).unwrap();
        b.resolve_journey_event(0).unwrap();
        assert_eq!(a.pending_route, b.pending_route);
        let options = a.pending_route.as_ref().unwrap();
        assert_eq!(options.len(), 3);
        let mut kinds: Vec<RouteNodeKind> = options.iter().map(|option| option.kind).collect();
        kinds.sort_by_key(|kind| match kind {
            RouteNodeKind::Battle => 0,
            RouteNodeKind::Rest => 1,
            RouteNodeKind::Merchant => 2,
            RouteNodeKind::Elite => 3,
            RouteNodeKind::BossGate => 4,
        });
        kinds.dedup();
        assert_eq!(kinds.len(), 3);
    }

    #[test]
    fn rest_route_heals_the_party_and_restores_a_heart() {
        let mut game = run(602);
        game.hearts = 3;
        game.units[0].health = 20;
        game.units[0].current_health = Some(4);
        set_route(&mut game, RouteNodeKind::Rest);
        game.choose_route(0).unwrap();
        assert_eq!(game.hearts, 4);
        assert_eq!(game.units[0].current_health, Some(9));
        assert_eq!(game.current_route, Some(RouteNodeKind::Rest));
        assert!(game.pending_route.is_none());
        assert_eq!(game.route_history.len(), 1);
    }

    #[test]
    fn merchant_route_grants_gold_and_is_recorded() {
        let mut game = run(603);
        let before = game.gold;
        set_route(&mut game, RouteNodeKind::Merchant);
        game.choose_route(0).unwrap();
        assert_eq!(game.gold, before + 75);
        assert_eq!(game.route_history[0].kind, RouteNodeKind::Merchant);
    }

    #[test]
    fn elite_route_changes_battle_difficulty_and_report() {
        let mut elite = run(604);
        let mut standard = run(604);
        elite.units[0].attack = 100;
        standard.units[0].attack = 100;
        set_route(&mut elite, RouteNodeKind::Elite);
        set_route(&mut standard, RouteNodeKind::Battle);
        elite.choose_route(0).unwrap();
        standard.choose_route(0).unwrap();
        elite.next_wave().unwrap();
        standard.next_wave().unwrap();
        let elite_report = elite.battle().unwrap();
        let standard_report = standard.battle().unwrap();
        assert_eq!(elite_report.route, Some(RouteNodeKind::Elite));
        assert_eq!(standard_report.route, Some(RouteNodeKind::Battle));
        assert!(elite_report.enemy_power > standard_report.enemy_power);
        assert!(elite_report.gold_awarded >= standard_report.gold_awarded);
    }

    #[test]
    fn route_selection_rejects_replay_and_invalid_indices() {
        let mut game = run(605);
        set_route(&mut game, RouteNodeKind::Battle);
        assert_eq!(game.choose_route(9), Err(GameError::InvalidRouteChoice));
        game.choose_route(0).unwrap();
        assert_eq!(game.choose_route(0), Err(GameError::NoJourneyRoute));
    }

    #[test]
    fn boss_gate_is_only_offered_for_a_boss_wave() {
        let mut game = run(606);
        set_route(&mut game, RouteNodeKind::BossGate);
        assert_eq!(game.choose_route(0), Err(GameError::InvalidRouteChoice));
        game.wave = 4;
        game.pending_route.as_mut().unwrap()[0].id = "test-route-5".to_string();
        game.choose_route(0).unwrap();
        game.next_wave().unwrap();
        let report = game.battle().unwrap();
        assert!(report.boss);
        assert_eq!(report.route, Some(RouteNodeKind::BossGate));
    }

    #[test]
    fn boss_gate_increases_ally_attack_damage_by_at_least_fifteen_percent() {
        let mut gate = run(609);
        let mut standard = run(609);
        gate.wave = 4;
        standard.wave = 4;

        set_route(&mut gate, RouteNodeKind::BossGate);
        gate.choose_route(0).unwrap();
        set_route(&mut standard, RouteNodeKind::Battle);
        standard.choose_route(0).unwrap();

        gate.next_wave().unwrap();
        standard.next_wave().unwrap();
        assert_eq!(gate.wave, 5);
        assert_eq!(standard.wave, 5);

        let gate_report = gate.battle().unwrap();
        let standard_report = standard.battle().unwrap();
        assert!(gate_report.boss);
        assert!(standard_report.boss);
        assert_eq!(gate_report.route, Some(RouteNodeKind::BossGate));
        assert_eq!(standard_report.route, Some(RouteNodeKind::Battle));

        let gate_hit = gate_report
            .events
            .iter()
            .find(|event| event.kind == BattleEventKind::AllyAttack)
            .unwrap()
            .amount;
        let standard_hit = standard_report
            .events
            .iter()
            .find(|event| event.kind == BattleEventKind::AllyAttack)
            .unwrap()
            .amount;
        assert_eq!(gate_hit, apply_boss_gate_bonus(standard_hit, true));
        assert!(gate_hit > standard_hit);
        assert_eq!(apply_boss_gate_bonus(standard_hit, false), standard_hit);
    }

    #[test]
    fn journey_event_is_seeded_and_reproducible() {
        let mut a = run(411);
        let mut b = run(411);
        a.battle().unwrap();
        b.battle().unwrap();
        assert_eq!(a.pending_event, b.pending_event);
        assert!(a.pending_event.as_ref().unwrap().choices.len() >= 2);
    }

    #[test]
    fn journey_event_must_be_resolved_before_next_wave() {
        let mut game = run(412);
        game.battle().unwrap();
        if game.phase == RunPhase::Intermission {
            assert_eq!(game.next_wave(), Err(GameError::JourneyEventRequired));
            game.resolve_journey_event(0).unwrap();
            assert!(game.pending_event.is_none());
            assert_eq!(game.next_wave(), Err(GameError::JourneyRouteRequired));
            game.choose_route(0).unwrap();
            assert!(game.next_wave().is_ok());
        }
    }

    #[test]
    fn journey_event_rejects_invalid_and_replayed_choices() {
        let mut game = run(413);
        game.battle().unwrap();
        if game.pending_event.is_some() {
            assert_eq!(
                game.resolve_journey_event(99),
                Err(GameError::InvalidJourneyChoice)
            );
            game.resolve_journey_event(0).unwrap();
            assert_eq!(
                game.resolve_journey_event(0),
                Err(GameError::NoJourneyEvent)
            );
            assert_eq!(game.event_history.len(), 1);
        }
    }

    #[test]
    fn resolved_journey_event_is_recorded_with_choice_and_outcome() {
        let mut game = run(414);
        game.battle().unwrap();
        if game.pending_event.is_some() {
            game.resolve_journey_event(0).unwrap();
            let resolution = game.event_history.last().unwrap();
            assert_eq!(resolution.event_id, format!("wave-{}-event", game.wave));
            assert_eq!(resolution.choice_index, 0);
            assert!(!resolution.outcome.is_empty());
        }
    }

    #[test]
    fn boss_timeline_contains_telegraph_events() {
        let mut game = run(306);
        game.wave = 5;
        let report = game.battle().unwrap();
        assert!(report.boss);
        assert!(
            report
                .events
                .iter()
                .any(|event| event.kind == BattleEventKind::BossTelegraph)
        );
    }

    #[test]
    fn legacy_class_aliases_and_unknown_save_fields_survive_round_trip() {
        let mut value = serde_json::to_value(GameState::new(20261126, "legacy-compat")).unwrap();
        value["ruleset_version"] = serde_json::json!(1);
        value["board"][0][0] = serde_json::json!("warrior");
        value["board"][0][1] = serde_json::json!("cavalry");
        value["board"][0][2] = serde_json::json!("spearman");
        value["board"][1][0] = serde_json::json!("duelist");
        value["units"][0]["class"] = serde_json::json!("warrior");
        value["units"][0]["armor"] = serde_json::json!(3);
        value["units"][0]["position"] = serde_json::json!({"x": 1, "y": 2});
        value["blast_available"] = serde_json::json!(true);
        value["campaign_metadata"] = serde_json::json!({"origin": "woodland", "season": 1});
        value["last_battle"] = serde_json::json!({
            "wave": 1, "boss": false, "army_power": 42, "enemy_power": 30,
            "victory": true, "damage_taken": 0, "gold_awarded": 15, "rounds": 2,
            "events": [
                {"kind": "move", "tick": 1, "actor_id": 1, "target_id": 1000000, "amount": 0, "position": {"x": 1, "y": 0}},
                {"kind": "attack", "tick": 2, "actor_id": 1, "target_id": 1000000, "amount": 7, "position": {"x": 2, "y": 0}},
                {"kind": "critical", "tick": 3, "actor_id": 2, "target_id": 1000000, "amount": 12, "position": {"x": 2, "y": 1}},
                {"kind": "leak", "tick": 4, "actor_id": 1000002, "target_id": null, "amount": 1},
                {"kind": "ability", "tick": 5, "actor_id": 3, "target_id": 1000002, "amount": 4},
                {"kind": "enemy_defeated", "tick": 6, "actor_id": 2, "target_id": 1000000, "amount": 0}
            ], "route": null, "allies": [], "enemies": [],
            "enemies_defeated": 3, "legacy_timeline": [{"tick": 1, "kind": "attack"}]
        });

        let mut game: GameState =
            serde_json::from_value(value).expect("old Slotbound save should deserialize");
        assert_eq!(game.board[0][0], UnitClass::Guardian);
        assert_eq!(game.board[0][1], UnitClass::Beast);
        assert_eq!(game.board[0][2], UnitClass::Cleric);
        assert_eq!(game.board[1][0], UnitClass::Rogue);
        assert_eq!(game.units[0].class, UnitClass::Guardian);
        assert!(game.units[0].legacy_fields.contains_key("armor"));
        assert!(game.units[0].legacy_fields.contains_key("position"));
        assert!(game.legacy_fields.contains_key("blast_available"));
        assert!(game.legacy_fields.contains_key("campaign_metadata"));
        let battle = game
            .last_battle
            .as_ref()
            .expect("legacy battle report is preserved");
        assert!(battle.legacy_fields.contains_key("enemies_defeated"));
        assert!(battle.legacy_fields.contains_key("legacy_timeline"));
        assert_eq!(battle.events[0].kind, BattleEventKind::Move);
        assert_eq!(battle.events[1].kind, BattleEventKind::Attack);
        assert_eq!(battle.events[2].kind, BattleEventKind::Critical);
        assert_eq!(battle.events[3].kind, BattleEventKind::Leak);
        assert_eq!(battle.events[3].target_id, 0);
        assert_eq!(battle.events[4].kind, BattleEventKind::Ability);
        assert_eq!(battle.events[5].kind, BattleEventKind::EnemyDefeated);
        assert!(battle.events[0].legacy_fields.contains_key("position"));

        game.migrate_legacy_state();
        let saved = serde_json::to_value(&game).expect("migrated save serializes");
        assert_eq!(saved["blast_available"], true);
        assert_eq!(saved["campaign_metadata"]["origin"], "woodland");
        assert_eq!(saved["units"][0]["armor"], 3);
        assert_eq!(saved["units"][0]["position"]["x"], 1);
        assert_eq!(saved["last_battle"]["enemies_defeated"], 3);
        assert_eq!(saved["last_battle"]["legacy_timeline"][0]["kind"], "attack");
        assert_eq!(saved["last_battle"]["events"][0]["position"]["x"], 1);
        assert_eq!(saved["last_battle"]["events"][1]["kind"], "attack");
        assert_eq!(saved["last_battle"]["events"][2]["kind"], "critical");
        assert_eq!(saved["last_battle"]["events"][3]["target_id"], 0);
        assert_eq!(saved["last_battle"]["events"][4]["kind"], "ability");
        assert_eq!(saved["last_battle"]["events"][5]["kind"], "enemy_defeated");
        assert_eq!(saved["board"][0][1], "beast");
        let reloaded: GameState =
            serde_json::from_value(saved).expect("round-tripped legacy save reloads");
        assert_eq!(reloaded, game);
    }
}
