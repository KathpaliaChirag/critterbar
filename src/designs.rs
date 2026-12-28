// CLAUDE 28-12-26 :: every design is one entry in this table: a character, a
// colour scheme and a scene. All characters are our own, in anime-inspired
// styles; none is taken from a show. To add a design, copy an entry and edit it.
//
// A character is 8 rows of head + 5 rows of body, 12 letters wide:
//   H hair or hat   h highlight   s skin   e eyes   c clothes   t trim   x extra
// Legs are shared by everyone and use the `legs` colour.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orb { Sun, Moon, Planet, BlockSun }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prop { BlockTree, Blossom, Pine, Tower, Crystal, Lantern, Bamboo, Coral, Gate, Cactus, Palm, Ship }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drift { Petals, Fireflies, Snow, Rain, Bubbles, Stars }

pub struct Design {
    pub key: &'static str,
    pub name: &'static str,
    pub hero: &'static str,
    pub head: [&'static str; 8],
    pub body: [&'static str; 5],
    /// H, h, c, t, x, legs
    pub wear: [u32; 6],
    pub skin: u32,
    // bar
    pub panel: u32,
    pub edge: u32,
    pub tile: u32,
    pub active: u32,
    pub accent: u32,
    // wallpaper
    pub sky: (u32, u32),
    pub far: u32,
    pub near: u32,
    pub orb: (Orb, u32),
    pub prop: (Prop, u32, u32),
    pub drift: (Drift, u32),
    /// Width of one step of the hills; large values look like blocks.
    pub block: i32,
}

const BODY_COAT: [&str; 5] = ["...ttttt....", "..cccccccs..", "..scccccc...", "...cctcc....", "...cccccc..."];
const BODY_SCARF: [&str; 5] = ["..ttttttt...", "tttcccccs...", "t..cccccc...", "...ccxxcc...", "...cccccc..."];
const BODY_PACK: [&str; 5] = ["..xcccccc...", ".xxctttccs..", ".xxctttcc...", "..xcccccc...", "...cccccc..."];
const BODY_DRESS: [&str; 5] = ["....ttt.....", "...cccccs...", "..scccccc...", "..cccccccc..", ".tttttttttt."];
const BODY_ARMOR: [&str; 5] = ["..xxccccxx..", "..xccttccs..", "..sccttcc...", "...tttttt...", "...cc..cc..."];

pub static DESIGNS: [Design; 19] = [
    Design {
        key: "blockland", name: "BLOCKLAND", hero: "MOSS",
        head: [".....hh.....", "....hHHh....", "...HHHHHH...", "..HHHHHHHH..", "..HHssssHH..", "..HsessesH..", "..HsssssssH.", "...HssssH..."],
        body: BODY_PACK, wear: [0x3f8f4f, 0x8ed65a, 0x3f8f4f, 0xd9b46a, 0x8a5a36, 0x5a4030], skin: 0xf5c9a3,
        panel: 0x4a3340, edge: 0x3fbf8f, tile: 0x6b4a55, active: 0x2f8f74, accent: 0xffc857,
        sky: (0x3b3f7a, 0xffb38a), far: 0x6f5f8f, near: 0x2f7f68, orb: (Orb::BlockSun, 0xffe08a),
        prop: (Prop::BlockTree, 0x2f8f5a, 0x6b4a2f), drift: (Drift::Fireflies, 0xfff08a), block: 8,
    },
    Design {
        key: "sakura", name: "SAKURA NIGHT", hero: "YUZU",
        head: ["..H......H..", "..HH....HH..", "..HhH..HhH..", "..HHHHHHHH..", ".HHHHHHHHHH.", ".HHssssssH..", ".HHsessesHH.", "..HssssssH.."],
        body: BODY_SCARF, wear: [0xf28c38, 0xfff1e6, 0x2f3a78, 0xe0475b, 0xffd75e, 0x1c1c30], skin: 0xf5c9a3,
        panel: 0x1d1a3a, edge: 0xff8fbf, tile: 0x332c5e, active: 0x8a4f9e, accent: 0xffd1e3,
        sky: (0x0e0b26, 0x6b3a6e), far: 0x2a2152, near: 0x15102e, orb: (Orb::Moon, 0xfff3d0),
        prop: (Prop::Blossom, 0xff8fbf, 0x3a2233), drift: (Drift::Petals, 0xffc2da), block: 2,
    },
    Design {
        key: "neon", name: "NEON ALLEY", hero: "VOLT",
        head: ["....HHHHH...", "...HHHHHHH..", "..HHHHHHHHH.", "..hhhhhhhhh.", "..Hsssssss..", "..xxxxxxxx..", "..sssssss...", "...sssss...."],
        body: BODY_COAT, wear: [0x2be4d8, 0xff3fa4, 0x2a2440, 0xff3fa4, 0x8ffcff, 0x17132a], skin: 0xd9a07a,
        panel: 0x120f22, edge: 0x2be4d8, tile: 0x241d42, active: 0x6a2a7a, accent: 0xff3fa4,
        sky: (0x080616, 0x3a1452), far: 0x1b1438, near: 0x0c0a1c, orb: (Orb::Moon, 0xff9bd2),
        prop: (Prop::Tower, 0x241c4a, 0x2be4d8), drift: (Drift::Rain, 0x7fdcff), block: 2,
    },
    Design {
        key: "ronin", name: "BAMBOO RONIN", hero: "KAEDE",
        head: [".....HH.....", "....HxxH....", "...HHHHHH...", "..HHHHHHHH..", "..HHssssHH..", "..HsessesH..", "..HssssssH..", "...Hssss...."],
        body: BODY_COAT, wear: [0x231a1f, 0x57404a, 0x9c2f3a, 0xe9d8b4, 0xc94f4f, 0x2b2b33], skin: 0xecbd96,
        panel: 0x1f2a22, edge: 0x9fc45a, tile: 0x34463a, active: 0x6b7f3a, accent: 0xe9d8b4,
        sky: (0x50707a, 0xe9d8b4), far: 0x6f8c6a, near: 0x2f4632, orb: (Orb::Sun, 0xd9534a),
        prop: (Prop::Bamboo, 0x7fae4a, 0x55803a), drift: (Drift::Petals, 0xd9e8a0), block: 2,
    },
    Design {
        key: "starbound", name: "STARBOUND", hero: "ORBI",
        head: ["....tttt....", "..ttccccttt.", "..tHHHHHHt..", ".tHHssssHHt.", ".tHsessesHt.", ".tHsssssssHt", "..tssssss t.", "...tttttt..."],
        body: BODY_ARMOR, wear: [0x6d4bd8, 0xb9a4ff, 0xe8eefc, 0x8fa6d8, 0xff9f43, 0x6a7aa8], skin: 0xf2c6a0,
        panel: 0x0b1026, edge: 0x7aa7ff, tile: 0x1b2450, active: 0x3a4fa0, accent: 0xffd166,
        sky: (0x02030d, 0x1c2560), far: 0x2b2f55, near: 0x494e78, orb: (Orb::Planet, 0xff9f6b),
        prop: (Prop::Crystal, 0x7ce0ff, 0x4aa0d8), drift: (Drift::Stars, 0xffffff), block: 4,
    },
    Design {
        key: "witch", name: "MOON WITCH", hero: "PIPPA",
        head: [".......HH...", ".....HHHH...", "....HHHHH...", "...xxxxxxx..", ".HHHHHHHHHH.", "..hsssssh...", "..hsessesh..", "..hsssssshh."],
        body: BODY_DRESS, wear: [0x3b2a5e, 0xc7542f, 0x2a1d46, 0xffc857, 0xffc857, 0x3a2a2a], skin: 0xf7cfae,
        panel: 0x231536, edge: 0xffa53f, tile: 0x3b2658, active: 0x7a3f8f, accent: 0xffc857,
        sky: (0x120a2c, 0x7a3f6a), far: 0x3a2555, near: 0x1d1232, orb: (Orb::Moon, 0xffe7a0),
        prop: (Prop::Lantern, 0xffa53f, 0x3a2233), drift: (Drift::Stars, 0xffe7a0), block: 2,
    },
    Design {
        key: "tidepool", name: "TIDEPOOL", hero: "MARIN",
        head: ["....HHHH....", "..HHHHHHHH..", ".HHHHhhHHHx.", ".HHssssssHH.", ".HHsessesHH.", "HH.ssssss.HH", "HH.ssssss.HH", "H...ssss...H"],
        body: BODY_DRESS, wear: [0x2fb8b0, 0x9ff0e0, 0xff8a70, 0xfff1d6, 0xff6f91, 0x2a6f8f], skin: 0xf4c8a8,
        panel: 0x08364a, edge: 0x6fe0d0, tile: 0x115468, active: 0x1f8a92, accent: 0xffd9a0,
        sky: (0x7fdcea, 0x05324a), far: 0x14607a, near: 0xc9a870, orb: (Orb::Sun, 0xd8fbff),
        prop: (Prop::Coral, 0xff7f8f, 0xffb36b), drift: (Drift::Bubbles, 0xd8fbff), block: 2,
    },
    Design {
        key: "frost", name: "FROST PEAK", hero: "YUKI",
        head: ["..HH....HH..", "..HtH..HtH..", "..HtH..HtH..", "..HHHHHHHH..", ".HHHHHHHHHH.", ".HhssssssH..", ".HhsessesH..", "..hssssssh.."],
        body: BODY_SCARF, wear: [0xf4f8ff, 0xc8d8f0, 0x5a86c8, 0xe0475b, 0xffffff, 0x33405e], skin: 0xf8d5bd,
        panel: 0x25344f, edge: 0xe8f4ff, tile: 0x3a4d70, active: 0x5a86c8, accent: 0xbfe6ff,
        sky: (0x1c2a52, 0xbcd8f0), far: 0x8fa8cc, near: 0xdbeaf8, orb: (Orb::Moon, 0xffffff),
        prop: (Prop::Pine, 0x2f5a6a, 0xeaf6ff), drift: (Drift::Snow, 0xffffff), block: 2,
    },
    Design {
        key: "ember", name: "EMBER FORGE", hero: "RIN",
        head: ["..H..H..H...", "..HH.HH.HH..", "..HHHHHHHHH.", ".HHhHHHhHH..", "..HHssssHH..", "..xsessesx..", "...ssssss...", "....ssss...."],
        body: BODY_ARMOR, wear: [0xd93a2b, 0xffb03a, 0x3a3440, 0xc9873a, 0x8a8f9f, 0x2a2430], skin: 0xc98e68,
        panel: 0x2a1514, edge: 0xff7a30, tile: 0x45221d, active: 0x9a3a22, accent: 0xffc15a,
        sky: (0x1a0a10, 0xc8532a), far: 0x4a1f24, near: 0x22100f, orb: (Orb::Sun, 0xffc15a),
        prop: (Prop::Crystal, 0xff7a30, 0xffc15a), drift: (Drift::Fireflies, 0xff9a40), block: 4,
    },
    Design {
        key: "idol", name: "IDOL STAGE", hero: "MIMI",
        head: ["..xx....xx..", ".HxxH..HxxH.", "HHHHHHHHHHHH", "HH.HhhhH.HH.", "HH.ssssss.HH", "H..sessess.H", "H..ssssss..H", "....ssss...."],
        body: BODY_DRESS, wear: [0xff7fb6, 0xffd0e6, 0x8a6bff, 0xffffff, 0xffe45e, 0xffffff], skin: 0xf9d2b8,
        panel: 0x3a1650, edge: 0xffe45e, tile: 0x5a2578, active: 0xd04f9a, accent: 0x8ff0ff,
        sky: (0x2a0f4a, 0xff8fc8), far: 0x6a2a8a, near: 0x3a1650, orb: (Orb::Planet, 0x8ff0ff),
        prop: (Prop::Lantern, 0xffe45e, 0x8a6bff), drift: (Drift::Stars, 0xffffff), block: 2,
    },
    Design {
        key: "shrine", name: "DAWN SHRINE", hero: "HANA",
        head: ["....HHHH....", "...HHxxHH...", "..HHHHHHHH..", ".HHHhHHhHHH.", ".HHssssssHH.", ".HHsessesHH.", ".H.ssssss.H.", ".H..ssss..H."],
        body: BODY_DRESS, wear: [0x1f1a2e, 0x6a5a8a, 0xfaf4ea, 0xd9433b, 0xd9433b, 0xd9433b], skin: 0xf6d0b0,
        panel: 0x4a1f28, edge: 0xffd98a, tile: 0x6b2e38, active: 0xb8433b, accent: 0xffe7b8,
        sky: (0x5a5f9a, 0xffd2a0), far: 0x8a6a8a, near: 0x4a3a52, orb: (Orb::Sun, 0xfff0c0),
        prop: (Prop::Gate, 0xd9433b, 0x3a2233), drift: (Drift::Petals, 0xffd0c0), block: 2,
    },
    Design {
        key: "dune", name: "DUNE RUNNER", hero: "SAFI",
        head: ["....HHHH....", "..HHHHHHHH..", ".HHhhhhhhHH.", ".HHssssssHH.", ".HxxxxxxxxH.", ".HHsessesHH.", "..HHHHHHHH..", "...HHHHHH..."],
        body: BODY_SCARF, wear: [0xe9d3a0, 0xc8a870, 0x8a5a3a, 0x2f8f9a, 0x3a3a48, 0x4a3426], skin: 0xb87c56,
        panel: 0x5a3a26, edge: 0xffd27a, tile: 0x7a5034, active: 0x2f8f9a, accent: 0xffe2a0,
        sky: (0x3a7fb0, 0xffd9a0), far: 0xc98a52, near: 0xe0ac66, orb: (Orb::Sun, 0xfff4c8),
        prop: (Prop::Cactus, 0x3f8f5a, 0x2f6f48), drift: (Drift::Fireflies, 0xfff0c0), block: 2,
    },
    Design {
        key: "cafe", name: "CAT CAFE", hero: "NEKO",
        head: ["..H......H..", "..HxH..HxH..", "..HHHHHHHH..", ".HHHHHHHHHH.", ".HhssssssHH.", ".HhsessesHH.", "..hssxxssh..", "...ssssss..."],
        body: BODY_DRESS, wear: [0x6a4432, 0xa9745a, 0x2f2a38, 0xfff4e6, 0xff9aa8, 0x2f2a38], skin: 0xf7d0b4,
        panel: 0x3e2c28, edge: 0xffb4a2, tile: 0x5c423a, active: 0xa86a58, accent: 0xffe5c8,
        sky: (0xffc9b0, 0xfff0d8), far: 0xd99a84, near: 0x8a5f50, orb: (Orb::Sun, 0xfffbe8),
        prop: (Prop::Lantern, 0xffd27a, 0x5c423a), drift: (Drift::Petals, 0xffffff), block: 2,
    },
    Design {
        key: "mecha", name: "MECHA DOCK", hero: "BOLT-7",
        head: [".....x......", ".....H......", "..HHHHHHHH..", ".HHhhhhhhHH.", ".HcccccccH..", ".HceeccEEcH.", ".HcccccccH..", "..HHHHHHHH.."],
        body: BODY_ARMOR, wear: [0x8f9bb0, 0xd8e0ee, 0x2a3550, 0xffb020, 0x4a78d0, 0x3a4258], skin: 0x6fe8ff,
        panel: 0x1c222e, edge: 0xffb020, tile: 0x2e3848, active: 0x3a62a8, accent: 0x6fe8ff,
        sky: (0x1a2436, 0x7a8aa0), far: 0x3c465a, near: 0x262d3a, orb: (Orb::Planet, 0x9fc4ff),
        prop: (Prop::Tower, 0x39455c, 0xffb020), drift: (Drift::Stars, 0xcfe8ff), block: 6,
    },
    Design {
        key: "spirit", name: "SPIRIT FOREST", hero: "KODA",
        head: ["..x......x..", "..xx....xx..", "...HHHHHH...", "..HHHHHHHH..", ".HHssssssHH.", ".HHsessesHH.", ".HHsssssHHH.", "..HHssssHH.."],
        body: BODY_COAT, wear: [0xe6f4e0, 0xbfe0c0, 0x2f6a5a, 0xbff5d0, 0xc8a060, 0x1f3a34], skin: 0xf0cba8,
        panel: 0x0f2a28, edge: 0x7fffd0, tile: 0x1c443e, active: 0x2f7a68, accent: 0xd0ffe8,
        sky: (0x041418, 0x1f6a60), far: 0x14443e, near: 0x08201e, orb: (Orb::Moon, 0xd0ffe8),
        prop: (Prop::Pine, 0x1f5a48, 0x7fffd0), drift: (Drift::Fireflies, 0x9fffd8), block: 2,
    },
    Design {
        key: "sunset", name: "ROOFTOP SUNSET", hero: "SORA",
        head: ["...HH.HHH...", "..HHHHHHHH..", ".HHHHHHHHHH.", ".HhHHHHhHHH.", "xxHssssHHxx.", "xxsessessxx.", "..ssssssss..", "...ssssss..."],
        body: BODY_COAT, wear: [0x3a4a8a, 0x6a7ac0, 0xf2f2f8, 0x2f3560, 0xff6f61, 0x2f3560], skin: 0xf3c59f,
        panel: 0x2e2148, edge: 0xff9f68, tile: 0x47336a, active: 0x8a4f8a, accent: 0xffd29a,
        sky: (0x3a3f8a, 0xff9f68), far: 0x6a3f6f, near: 0x2e2148, orb: (Orb::Sun, 0xffe0a0),
        prop: (Prop::Tower, 0x47336a, 0xffd29a), drift: (Drift::Petals, 0xffd0a0), block: 2,
    },
    // CLAUDE 28-12-26 :: an original sea-adventure crew of our own.
    Design {
        key: "captain", name: "HIGH SEAS", hero: "CAPTAIN BRINE",
        head: ["...HHHHHH...", "..HHHxxHHH..", ".HHHHHHHHHH.", "HHttttttttHH", "..hssssssh..", "..hsessesh..", "..hsssssshh.", "...hhhhhh..."],
        body: BODY_COAT, wear: [0x23284a, 0xd8dde8, 0x5a2f7a, 0xe0b040, 0xf4f4f4, 0x2a2230], skin: 0xd8a47c,
        panel: 0x5a3b28, edge: 0xe0b040, tile: 0x76503a, active: 0x2a6f8f, accent: 0xffdc8a,
        sky: (0x2f6fb0, 0xffd9a8), far: 0x2f7f9f, near: 0x1f5f86, orb: (Orb::Sun, 0xfff2c0),
        prop: (Prop::Ship, 0x6b4430, 0xf2ead8), drift: (Drift::Bubbles, 0xe8fbff), block: 2,
    },
    Design {
        key: "lookout", name: "PALM COVE", hero: "GALE",
        head: ["....xxxx....", "...xxxxxxx..", "..HHHHHHHHx.", ".HHHhHHhHHH.", ".HHssssssHH.", ".HHsessesHH.", ".HH.ssss.HH.", ".H...ss...H."],
        body: BODY_SCARF, wear: [0x4a3a8a, 0x8a7ad0, 0x2f9a8a, 0xf4f0e0, 0xc0e050, 0x3a3048], skin: 0xa86e4c,
        panel: 0x6a5232, edge: 0x6fd08a, tile: 0x87693f, active: 0x2f8a8a, accent: 0xfff0b0,
        sky: (0x49b0d8, 0xe8fbf0), far: 0x2f9fb0, near: 0xe6c988, orb: (Orb::Sun, 0xfffbe0),
        prop: (Prop::Palm, 0x2f9a5a, 0x8a6236), drift: (Drift::Petals, 0xffffff), block: 2,
    },
    Design {
        key: "galley", name: "MIDNIGHT HARBOUR", hero: "PEPPER",
        head: ["...tttttt...", "..tttttttt..", "..tttttttt..", "...tttttt...", "..HHssssHH..", "..HsessesH..", "..ssssssss..", "...sxxxxs..."],
        body: BODY_DRESS, wear: [0x7a2f3a, 0xb85a5a, 0xf4f0ea, 0xffffff, 0xd9734a, 0x23304a], skin: 0xf0c098,
        panel: 0x1c2438, edge: 0xffb45a, tile: 0x2c3a58, active: 0x3a6a9a, accent: 0xffd590,
        sky: (0x0a1030, 0x35508a), far: 0x14325a, near: 0x0c2240, orb: (Orb::Moon, 0xf4f0d8),
        prop: (Prop::Ship, 0x3a2a38, 0xcfd8ea), drift: (Drift::Stars, 0xfff0c0), block: 2,
    },
];
