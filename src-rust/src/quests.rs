use std::sync::OnceLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestInfo {
    pub id: String,
    pub title: String,
    pub game_title: String,
    pub publisher: String,
    pub application_id: String,
    pub exe_name: String,
    pub steam_app_id: Option<u64>,
    pub orbs_reward: u32,
    pub required_minutes: u32,
    pub icon_color: String,
    pub badge: String,
    pub needs_rpc: bool,
    #[serde(default)]
    pub reward_label: Option<String>,
    #[serde(default)]
    pub requires_real_game: bool,
}

static ACTIVE_QUESTS: OnceLock<Vec<QuestInfo>> = OnceLock::new();

pub fn get_active_quests() -> &'static [QuestInfo] {
    ACTIVE_QUESTS.get_or_init(|| {
        vec![
        QuestInfo {
            id: "fc27".to_string(),
            title: "EA SPORTS FC™ 27".to_string(),
            game_title: "EA Sports FC 27".to_string(),
            publisher: "Electronic Arts".to_string(),
            application_id: "1531874756096295054".to_string(),
            exe_name: "fc27.exe".to_string(),
            steam_app_id: Some(4080220),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#22c55e".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "cod_mw4".to_string(),
            title: "Call of Duty: Modern Warfare 4".to_string(),
            game_title: "Call of Duty: Modern Warfare 4".to_string(),
            publisher: "Activision".to_string(),
            application_id: "1319762145893699705".to_string(),
            exe_name: "cod.exe".to_string(),
            steam_app_id: Some(1938090),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#3b82f6".to_string(),
            badge: "Steam Verified".to_string(),
            needs_rpc: false,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "where_winds_meet".to_string(),
            title: "Where Winds Meet (Anniversary)".to_string(),
            game_title: "Where Winds Meet".to_string(),
            publisher: "NetEase".to_string(),
            application_id: "1437509662303059998".to_string(),
            exe_name: "wwm.exe".to_string(),
            steam_app_id: Some(2324650),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#eab308".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "once_human".to_string(),
            title: "Once Human Free Expansion".to_string(),
            game_title: "Once Human".to_string(),
            publisher: "Starry Studio".to_string(),
            application_id: "1255734267426668584".to_string(),
            exe_name: "oncehuman.exe".to_string(),
            steam_app_id: Some(2139460),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#a855f7".to_string(),
            badge: "Steam Verified".to_string(),
            needs_rpc: false,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "nights_in_forest".to_string(),
            title: "99 Nights in the Forest".to_string(),
            game_title: "99 Nights in the Forest".to_string(),
            publisher: "ROBLOX".to_string(),
            application_id: "1297593282218000000".to_string(),
            exe_name: "RobloxPlayerBeta.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#ec4899".to_string(),
            badge: "Direct Process".to_string(),
            needs_rpc: false,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "firefox".to_string(),
            title: "Firefox Browser Quest".to_string(),
            game_title: "Firefox".to_string(),
            publisher: "Mozilla".to_string(),
            application_id: "1298374281982736123".to_string(),
            exe_name: "firefox.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#f97316".to_string(),
            badge: "Direct Process".to_string(),
            needs_rpc: false,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "endfield".to_string(),
            title: "Arknights: Endfield (Now on Steam)".to_string(),
            game_title: "Arknights: Endfield".to_string(),
            publisher: "GRYPHLINE".to_string(),
            application_id: "1461154307171811401".to_string(),
            exe_name: "endfield.exe".to_string(),
            steam_app_id: Some(4732690),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#06b6d4".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "monster_hunter".to_string(),
            title: "Monster Hunter Outlanders".to_string(),
            game_title: "Monster Hunter Outlanders".to_string(),
            publisher: "TiMi Studio Group".to_string(),
            application_id: "1310928301928301928".to_string(),
            exe_name: "monsterhunter.exe".to_string(),
            steam_app_id: Some(3200000),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#10b981".to_string(),
            badge: "Steam Verified".to_string(),
            needs_rpc: false,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "maplestory".to_string(),
            title: "MapleStory Classic World".to_string(),
            game_title: "MapleStory Classic World".to_string(),
            publisher: "Nexon".to_string(),
            application_id: "1565580212664795249".to_string(),
            exe_name: "mscw/maplestory.exe".to_string(),
            steam_app_id: Some(216150),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#f97316".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "wow_forever".to_string(),
            title: "World of Warcraft: Forever".to_string(),
            game_title: "World of Warcraft: Forever".to_string(),
            publisher: "Blizzard Entertainment".to_string(),
            application_id: "1553234742529364018".to_string(),
            exe_name: "_forever_/wow.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#eab308".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "honkai_star_rail".to_string(),
            title: "Honkai: Star Rail".to_string(),
            game_title: "Honkai: Star Rail".to_string(),
            publisher: "HoYoverse".to_string(),
            application_id: "1432798014786764871".to_string(),
            exe_name: "StarRail.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#6366f1".to_string(),
            badge: "Direct Process".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "fortnite".to_string(),
            title: "Fortnite Infinite".to_string(),
            game_title: "Fortnite".to_string(),
            publisher: "Epic Games".to_string(),
            application_id: "1402418703554842694".to_string(),
            exe_name: "FortniteClient-Win64-Shipping.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#38bdf8".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "zenless_zone_zero".to_string(),
            title: "Zenless Zone Zero Ver.3.4".to_string(),
            game_title: "Zenless Zone Zero".to_string(),
            publisher: "HoYoverse".to_string(),
            application_id: "1257819671114289184".to_string(),
            exe_name: "ZenlessZoneZero Game/ZenlessZoneZero.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#facc15".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "ttk_infected".to_string(),
            title: "TTK Testing [INFECTED]".to_string(),
            game_title: "ROBLOX".to_string(),
            publisher: "ROBLOX".to_string(),
            application_id: "363445589247131668".to_string(),
            exe_name: "RobloxPlayerBeta.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#ef4444".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "petit_planet".to_string(),
            title: "Petit Planet Official Launch".to_string(),
            game_title: "Petit Planet".to_string(),
            publisher: "HoYoverse".to_string(),
            application_id: "1555078804370890823".to_string(),
            exe_name: "PetitPlanet.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#34d399".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "marathon_open_week".to_string(),
            title: "Marathon Symbiosis (Open Play Week)".to_string(),
            game_title: "Marathon".to_string(),
            publisher: "Bungie".to_string(),
            application_id: "1504948047837270238".to_string(),
            exe_name: "Marathon/Marathon.exe".to_string(),
            steam_app_id: Some(3065800),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#a3e635".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "warframe_tau_play".to_string(),
            title: "Warframe Tau Play".to_string(),
            game_title: "Warframe".to_string(),
            publisher: "Digital Extremes".to_string(),
            application_id: "1402418586244612216".to_string(),
            exe_name: "Warframe.x64.exe".to_string(),
            steam_app_id: Some(230410),
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#38bdf8".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("Brysko Avatar Decoration".to_string()),
            requires_real_game: false,
        },
        QuestInfo {
            id: "marvel_rivals_s11_5".to_string(),
            title: "Marvel Rivals S11.5 Play".to_string(),
            game_title: "Marvel Rivals".to_string(),
            publisher: "NetEase Games".to_string(),
            application_id: "1314395942253756416".to_string(),
            exe_name: "win64/marvel-win64-shipping.exe".to_string(),
            steam_app_id: Some(2767030),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#ef4444".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "stalzone".to_string(),
            title: "STALZONE".to_string(),
            game_title: "STALZONE".to_string(),
            publisher: "EXBO".to_string(),
            application_id: "1124351909235539978".to_string(),
            exe_name: "bin/stalzonew.exe".to_string(),
            steam_app_id: Some(1818450),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#f97316".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "old_school_runescape".to_string(),
            title: "Old School RuneScape".to_string(),
            game_title: "Old School RuneScape".to_string(),
            publisher: "Jagex".to_string(),
            application_id: "1180205756998488064".to_string(),
            exe_name: "win64/osclient.exe".to_string(),
            steam_app_id: Some(1343370),
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#22c55e".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("Gnome Child Avatar Decoration".to_string()),
            requires_real_game: false,
        },
        QuestInfo {
            id: "capcom_holiday".to_string(),
            title: "Capcom Holiday".to_string(),
            game_title: "Resident Evil Requiem".to_string(),
            publisher: "Capcom".to_string(),
            application_id: "1456485028350656512".to_string(),
            exe_name: "re9.exe".to_string(),
            steam_app_id: Some(3764200),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#ef4444".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "silver_palace".to_string(),
            title: "Silver Palace: Be The Detective".to_string(),
            game_title: "Silver Palace".to_string(),
            publisher: "Elementa".to_string(),
            application_id: "1462282969900122143".to_string(),
            exe_name: "SilverPalaceClient-Win64-Shipping.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#a855f7".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "path_of_exile_2".to_string(),
            title: "Path of Exile 2".to_string(),
            game_title: "Path of Exile 2".to_string(),
            publisher: "Grinding Gear Games".to_string(),
            application_id: "1328876348361412619".to_string(),
            exe_name: "path of exile 2/pathofexilesteam.exe".to_string(),
            steam_app_id: Some(2694490),
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#f59e0b".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("Savior Avatar Decoration".to_string()),
            requires_real_game: false,
        },
        QuestInfo {
            id: "ark_survival_ascended".to_string(),
            title: "ARK: Survival Ascended".to_string(),
            game_title: "ARK: Survival Ascended".to_string(),
            publisher: "Studio Wildcard".to_string(),
            application_id: "1166979555806949406".to_string(),
            exe_name: "win64/arkascended_be.exe".to_string(),
            steam_app_id: Some(2399830),
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#14b8a6".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("Noglin Avatar Decoration".to_string()),
            requires_real_game: false,
        },
        QuestInfo {
            id: "aniimo_s2".to_string(),
            title: "Aniimo Season 2".to_string(),
            game_title: "Aniimo".to_string(),
            publisher: "Pawprint".to_string(),
            application_id: "1468082130474111047".to_string(),
            exe_name: "aniimo.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#ec4899".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "exodus_demo".to_string(),
            title: "EXODUS Demo".to_string(),
            game_title: "EXODUS".to_string(),
            publisher: "Wizards of the Coast".to_string(),
            application_id: "1579636392680751104".to_string(),
            exe_name: "exodus-win64-shipping.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#22d3ee".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "invokers_titan_legacy".to_string(),
            title: "Invokers: Titan Legacy".to_string(),
            game_title: "Invokers: Titan Legacy".to_string(),
            publisher: "HitZone".to_string(),
            application_id: "1547021075949293579".to_string(),
            exe_name: "invokers.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#f59e0b".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "escape_the_backrooms".to_string(),
            title: "Escape the Backrooms".to_string(),
            game_title: "Escape the Backrooms".to_string(),
            publisher: "Secret Mode".to_string(),
            application_id: "1162085521816813721".to_string(),
            exe_name: "win64/backrooms-win64-shipping.exe".to_string(),
            steam_app_id: Some(1943950),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#eab308".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "build_a_bakery".to_string(),
            title: "Build a Bakery".to_string(),
            game_title: "ROBLOX".to_string(),
            publisher: "ROBLOX".to_string(),
            application_id: "363445589247131668".to_string(),
            exe_name: "RobloxPlayerBeta.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#f472b6".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "stranger_than_heaven".to_string(),
            title: "STRANGER THAN HEAVEN Prologue Demo".to_string(),
            game_title: "Stranger Than Heaven".to_string(),
            publisher: "SEGA".to_string(),
            application_id: "1515195453799665706".to_string(),
            exe_name: "stranger than heaven.exe".to_string(),
            steam_app_id: Some(4260840),
            orbs_reward: 700,
            required_minutes: 15,
            icon_color: "#fbbf24".to_string(),
            badge: "Console / Steam & RPC".to_string(),
            needs_rpc: true,
            reward_label: None,
            requires_real_game: false,
        },
        QuestInfo {
            id: "yugioh_master_duel".to_string(),
            title: "Yu-Gi-Oh! Master Duel: Dark Burning Attack".to_string(),
            game_title: "Yu-Gi-Oh! Master Duel".to_string(),
            publisher: "Konami Digital Entertainment".to_string(),
            application_id: "1140238527980916757".to_string(),
            exe_name: "yu-gi-oh!  master duel/masterduel.exe".to_string(),
            steam_app_id: Some(1449850),
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#a855f7".to_string(),
            badge: "Steam & Local RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("Dark Burning Attack Avatar Decoration".to_string()),
            requires_real_game: false,
        },
        QuestInfo {
            id: "genshin_impact".to_string(),
            title: "Genshin Impact 7.2".to_string(),
            game_title: "Genshin Impact".to_string(),
            publisher: "HoYoverse".to_string(),
            application_id: "762434991303950386".to_string(),
            exe_name: "genshinimpact.exe".to_string(),
            steam_app_id: None,
            orbs_reward: 0,
            required_minutes: 15,
            icon_color: "#38bdf8".to_string(),
            badge: "Direct Process & RPC".to_string(),
            needs_rpc: true,
            reward_label: Some("In-Game Rewards Bundle".to_string()),
            requires_real_game: false,
        },
    ]
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_december_quests_configured() {
        let quests = get_active_quests();
        let fn_q = quests.iter().find(|q| q.id == "fortnite").expect("fortnite quest missing");
        assert_eq!(fn_q.application_id, "1402418703554842694");
        assert_eq!(fn_q.orbs_reward, 700);

        let zzz = quests.iter().find(|q| q.id == "zenless_zone_zero").expect("zzz quest missing");
        assert_eq!(zzz.application_id, "1257819671114289184");
        assert_eq!(zzz.exe_name, "ZenlessZoneZero Game/ZenlessZoneZero.exe");

        let ttk = quests.iter().find(|q| q.id == "ttk_infected").expect("ttk_infected quest missing");
        assert_eq!(ttk.application_id, "363445589247131668");

        let pp = quests.iter().find(|q| q.id == "petit_planet").expect("petit_planet quest missing");
        assert_eq!(pp.application_id, "1555078804370890823");
        assert_eq!(pp.exe_name, "PetitPlanet.exe");
    }

    #[test]
    fn test_wow_forever_quest_configured() {
        let quests = get_active_quests();
        let wow = quests.iter().find(|q| q.id == "wow_forever").expect("wow_forever quest missing");
        assert_eq!(wow.application_id, "1553234742529364018");
        assert_eq!(wow.exe_name, "_forever_/wow.exe");
        assert_eq!(wow.orbs_reward, 700);
    }

    #[test]
    fn test_honkai_star_rail_quest_configured() {
        let quests = get_active_quests();
        let hsr = quests.iter().find(|q| q.id == "honkai_star_rail").expect("honkai_star_rail quest missing");
        assert_eq!(hsr.application_id, "1432798014786764871");
        assert_eq!(hsr.exe_name, "StarRail.exe");
        assert_eq!(hsr.orbs_reward, 700);
    }

    #[test]
    fn test_maplestory_quest_configured() {
        let quests = get_active_quests();
        let ms = quests.iter().find(|q| q.id == "maplestory").expect("maplestory quest missing");
        assert_eq!(ms.application_id, "1565580212664795249");
        assert_eq!(ms.steam_app_id, Some(216150));
        assert_eq!(ms.exe_name, "mscw/maplestory.exe");
        assert_eq!(ms.orbs_reward, 700);
    }

    #[test]
    fn test_fc27_quest_configured() {
        let quests = get_active_quests();
        let fc27 = quests.iter().find(|q| q.id == "fc27").expect("fc27 quest missing");
        assert_eq!(fc27.application_id, "1531874756096295054");
        assert_eq!(fc27.steam_app_id, Some(4080220));
        assert!(fc27.needs_rpc);
        assert_eq!(fc27.orbs_reward, 700);
    }

    #[test]
    fn test_all_quests_reward_orbs() {
        let quests = get_active_quests();
        assert!(quests.len() >= 6);
        for q in quests {
            assert!(q.orbs_reward > 0 || q.reward_label.is_some());
            assert_eq!(q.required_minutes, 15);
            assert!(!q.requires_real_game, "quest {} should use stub farming", q.id);
        }
    }

    #[test]
    fn test_new_quests_use_stub_farm_and_rpc() {
        let quests = get_active_quests();
        for id in [
            "marathon_open_week",
            "warframe_tau_play",
            "marvel_rivals_s11_5",
            "stalzone",
            "old_school_runescape",
            "capcom_holiday",
            "silver_palace",
            "path_of_exile_2",
            "ark_survival_ascended",
            "aniimo_s2",
            "exodus_demo",
            "endfield",
            "invokers_titan_legacy",
            "escape_the_backrooms",
            "build_a_bakery",
            "stranger_than_heaven",
            "yugioh_master_duel",
            "genshin_impact",
        ] {
            let q = quests.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("missing quest {}", id));
            assert!(!q.requires_real_game);
            assert!(q.needs_rpc);
        }
    }
}
