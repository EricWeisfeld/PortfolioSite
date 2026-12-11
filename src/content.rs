//! Everything the site says lives here, so filling it in never means touching
//! the layout. A text left empty ("") is simply not shown.

use dioxus::prelude::*;

pub struct Profile {
    pub name: &'static str,
    /// A short line under your name, such as "Software engineer".
    pub role: &'static str,
    /// One or two sentences at the top of the page.
    pub intro: &'static str,
    /// The About section, one entry per paragraph.
    pub about: &'static [&'static str],
    /// Skills, in titled groups beside the About text.
    pub skills: &'static [SkillGroup],
    pub email: &'static str,
    /// Shown in the hero and the contact section.
    pub links: &'static [Link],
}

pub struct SkillGroup {
    pub title: &'static str,
    pub items: &'static [&'static str],
}

pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

pub struct Project {
    pub name: &'static str,
    pub url: &'static str,
    /// The address shown in the screenshot's browser bar.
    pub domain: &'static str,
    pub image: Asset,
    pub image_alt: &'static str,
    /// The project's own color, used for its highlights.
    pub accent: &'static str,
    pub kind: &'static str,
    pub period: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub highlights: &'static [&'static str],
    pub tech: &'static [&'static str],
    /// A public repository, if there is one.
    pub source: &'static str,
}

/// A game shown by its screenshots rather than a live link.
pub struct GodotGame {
    pub name: &'static str,
    pub accent: &'static str,
    pub kind: &'static str,
    pub period: &'static str,
    pub summary: &'static str,
    pub highlights: &'static [&'static str],
    pub tech: &'static [&'static str],
    pub gallery: Gallery,
    /// The first is shown largest.
    pub shots: &'static [Shot],
    /// A public repository, if there is one.
    pub source: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Gallery {
    /// Landscape: the first shot large, the rest in a row beneath it.
    Wide,
    /// Portrait phone screens, side by side.
    Phone,
}

pub struct Shot {
    pub image: Asset,
    pub alt: &'static str,
}

pub const PROFILE: Profile = Profile {
    name: "Eric Weisfeld",
    role: "Software engineer at UKG",
    intro: "I'm a full-stack engineer by day. In my spare time I make games: browser games in Rust, and desktop and mobile games in Godot. Here are the ones I've been working on.",
    about: &[
        "Since 2023 I've been a software engineer at UKG, working on the UKG Onboarding application as a full-stack developer and DevOps engineer. I plan and build new features, lead modernization and data-integration work between applications, handle customer-facing incidents and help manage deployments.",
        "I studied Computer Science at the University of Florida, with minors in Digital Arts & Sciences and Philosophy. Games have always been where those meet for me, and these projects are where I dig into simulation, AI opponents and real-time multiplayer.",
    ],
    skills: &[
        SkillGroup {
            title: "At work",
            items: &["C# / .NET", "TypeScript", "Angular", "RxJS", "NX", "Java", "MongoDB", "PostgreSQL"],
        },
        SkillGroup {
            title: "In my projects",
            items: &["Rust", "WebAssembly", "Dioxus", "WebSockets", "SurrealDB", "Docker", "GitHub Actions"],
        },
    ],
    email: "ericweisfeld@gmail.com",
    links: &[
        Link { label: "GitHub", url: "https://github.com/EricWeisfeld" },
        Link { label: "LinkedIn", url: "" },
        Link { label: "Résumé", url: "" },
    ],
};

pub const PROJECTS: &[Project] = &[
    Project {
        name: "Pairadox",
        url: "https://pairadox.gateway3.net/",
        domain: "pairadox.gateway3.net",
        image: asset!("/assets/pairadox.jpg"),
        image_alt: "Pairadox's home screen: creatures roaming a windswept savanna biome, with the Play panel below",
        accent: "#b9a6ff",
        kind: "Browser game",
        period: "2026 · in development",
        tagline: "A competitive 2v2 creature battler where every week brings a brand-new, generated format.",
        description: "Each format is generated from scratch with its own roster of creatures, types, moves, abilities and optional rules, so the metagame resets every week. Players build teams of creatures and battle an AI opponent or each other online.",
        highlights: &[
            "Format generator that builds a balanced roster each week, pricing every creature's kit against a power budget",
            "Battle engine and AI in pure Rust, shared by the browser and the online server so both play by identical rules",
            "AI runs on its own Web Worker thread, keeping the page responsive while it searches",
            "Online lobbies, matchmaking queue and accounts on a Rust server backed by SurrealDB",
            "Command-line simulator that runs thousands of AI-vs-AI battles to produce balance reports",
        ],
        tech: &["Rust", "Dioxus", "WebAssembly", "WebSockets", "SurrealDB", "Docker", "GitHub Actions"],
        source: "",
    },
    Project {
        name: "PFL: Pokémon Football League",
        url: "https://pfl.gateway3.net/",
        domain: "pfl.gateway3.net",
        image: asset!("/assets/pfl.jpg"),
        image_alt: "PFL's home screen: a football field hero and cards for the Campaign, Draft & season and Team builder modes",
        accent: "#7ee2a8",
        kind: "Browser game · fan project",
        period: "2026",
        tagline: "A football strategy game: recruit, draft and coach a team of Pokémon through full simulated games.",
        description: "Build a 31-player roster under a salary cap, then call plays down by down while the game simulates every route, throw and tackle. Includes a regional campaign, snake-draft leagues with full seasons, a team builder and online multiplayer.",
        highlights: &[
            "Play simulation driven by each Pokémon's stats, height and weight: pass flight, route running, defender reaction times and contested catches",
            "Eleven-stage campaign with a salary cap and region-by-region unlocks",
            "Snake drafts against AI managers, then full league seasons",
            "Online multiplayer for up to eight coaches: a timed live draft, then a bracket with shot-clock play calling",
            "Seeded, deterministic simulation, so any match replays exactly",
        ],
        tech: &["Rust", "Dioxus", "WebAssembly", "WebSockets", "Docker"],
        source: "",
    },
];

pub const GODOT_GAMES: &[GodotGame] = &[
    GodotGame {
        name: "Legends of Azaria",
        accent: "#e8b86b",
        kind: "3D party RPG",
        period: "2026 · in development",
        summary: "A party-based fantasy RPG set in a generated world. Nations, cultures and their histories are generated first, and the towns, people and quests grow out of them. You lead a party of four, exploring in real time and fighting in turn-based tactical combat.",
        highlights: &[
            "World generation that gives each nation its own culture, government and history, which shape names, architecture and quests",
            "Procedural settlements, from hamlets to towns, with streets, households, residents and enterable interiors",
            "Tactical combat with action points, stamina, mana and cooldowns, and a classless skill tree with martial, arcane and hybrid paths",
        ],
        tech: &["Godot 4.6", "C#", "3D", "Procedural generation"],
        gallery: Gallery::Wide,
        shots: &[
            Shot { image: asset!("/assets/godot/azaria-town.jpg"), alt: "Legends of Azaria: the party crossing a generated village square toward a quest encounter" },
            Shot { image: asset!("/assets/godot/azaria-wolves.jpg"), alt: "Legends of Azaria: the party approaching wolves at a logging camp in the forest" },
            Shot { image: asset!("/assets/godot/azaria-village.jpg"), alt: "Legends of Azaria: a generated village seen from above, with streets, a square, a church and a farm" },
            Shot { image: asset!("/assets/godot/azaria-square.jpg"), alt: "Legends of Azaria: a village square with a well, market stalls and timber-framed houses" },
        ],
        source: "",
    },
    GodotGame {
        name: "Ace Star Pilot",
        accent: "#5aa9ff",
        kind: "Mobile tactics",
        period: "2026",
        summary: "Turn-based space dogfighting for phones. Each turn you plot every fighter's maneuver while the enemy plots theirs, then both sides fly and fire at once. A run is a short roguelite campaign where pilots level up, learn new maneuvers and stay dead if they're shot down.",
        highlights: &[
            "Simultaneous turns with arc-based flight, momentum, asteroids, nebulae and live threat and targeting previews",
            "Roguelite runs across three sectors of branching stops, with hull damage that carries between battles",
            "Portrait, one-handed touch controls and a camera that frames the action each turn",
        ],
        tech: &["Godot 4.6", "C#", "Mobile", "Game AI"],
        gallery: Gallery::Phone,
        shots: &[
            Shot { image: asset!("/assets/godot/ace-plan.jpg"), alt: "Ace Star Pilot: planning a turn, with a fighter's flight arc and firing cone among asteroids" },
            Shot { image: asset!("/assets/godot/ace-combat.jpg"), alt: "Ace Star Pilot: a turn playing out, with fighters trading fire and damage numbers" },
            Shot { image: asset!("/assets/godot/ace-levelup.jpg"), alt: "Ace Star Pilot: a pilot reaching level 2 and choosing a new maneuver to learn" },
        ],
        source: "",
    },
    GodotGame {
        name: "Dungeon of the Time Lord",
        accent: "#a3d977",
        kind: "Deckbuilding roguelike",
        period: "2026 · prototype",
        summary: "A party deckbuilder. Three heroes, such as the Bee Boxer, the Spellslinger and the Elven Ranger, each bring their own deck and hand but share one pool of energy, and many cards reach across to shield or power up an ally. Runs branch through themed territories of fights, events, shops and rest stops.",
        highlights: &[
            "Party card combat with per-hero decks, a shared energy pool and cards that interact across the party",
            "Branching runs where each territory's faction shapes the encounters ahead",
            "Level-ups with class-weighted perk choices, and a Test Lab for building any party and launching any encounter",
        ],
        tech: &["Godot 4.6", "C#", ".NET 8"],
        gallery: Gallery::Wide,
        shots: &[
            Shot { image: asset!("/assets/godot/dungeon-combat.jpg"), alt: "Dungeon of the Time Lord: the three heroes facing an Iron Turtle, each with their own hand of cards" },
            Shot { image: asset!("/assets/godot/dungeon-map.jpg"), alt: "Dungeon of the Time Lord: choosing a path between insect, neutral and beast territory" },
            Shot { image: asset!("/assets/godot/dungeon-shop.jpg"), alt: "Dungeon of the Time Lord: the shop, offering cards for each hero" },
        ],
        source: "",
    },
];
